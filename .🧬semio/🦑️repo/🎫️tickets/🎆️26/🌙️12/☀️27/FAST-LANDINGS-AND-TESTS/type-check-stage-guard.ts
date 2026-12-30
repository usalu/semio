/** 🚦️ What `type-check-stage.ts` holds before it checks, in this order: the hub is not quiet, it is the only type check of the machine, and it runs niced under a memory grant. */
import {execFileSync,spawn} from "node:child_process";
import {existsSync,mkdirSync,readdirSync,readFileSync,rmdirSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {homedir,setPriority,getPriority} from "node:os";
import {isAbsolute,join} from "node:path";

export const TYPE_CHECK_LOCK_V1="type-check-stage.lock";
export const TYPE_CHECK_WAITING_V1="type-check-stage.waiting";
export const TYPE_CHECK_FIRST_V1="type-check-stage.first.json";
export const TYPE_CHECK_MEGABYTES_V1=5120;
export type GuardPortsV1=Readonly<{folder:string;environment:Readonly<Record<string,string|undefined>>;say:(line:string)=>void;sleep:(milliseconds:number)=>Promise<void>;pid?:number;slot?:boolean;rank?:number;ticket?:string}>;
/** 🎟️ Who holds the lock or waits for it; `asking` names its ticket as long as it holds the place without the memory. */
type HolderV1={pid:number;started:string;since:string;asking?:string};

/** 🕰️ When a process started, as the system tells it, or `undefined` when there is none: with the number this names one process, also after the number is used again. */
export function processStartV1(pid:number):string|undefined{
 try{
  const found=process.platform==="win32"?execFileSync("powershell",["-NoProfile","-Command",`(Get-Process -Id ${pid}).StartTime.ToString('o')`],{encoding:"utf8",stdio:["ignore","pipe","ignore"]}):execFileSync("ps",["-o","lstart=","-p",String(pid)],{encoding:"utf8",stdio:["ignore","pipe","ignore"],env:{...process.env,LC_ALL:"C"}});
  return found.trim()||undefined;
 }catch{return undefined;}
}

/** 🎫️ The megabytes of the capacity grant this process runs under; 0 without one. */
export function grantedMegabytesV1(environment:Readonly<Record<string,string|undefined>>):number{
 try{
  const plan=JSON.parse(environment.SEMIO_HOST_CAPACITY_PLAN??"") as {id?:string;memoryMegabytes?:number};
  return plan.id===environment.SEMIO_HOST_CAPACITY_GRANT?plan.memoryMegabytes??0:0;
 }catch{return 0;}
}

const holderOf=(file:string):HolderV1|undefined=>{try{return JSON.parse(readFileSync(file,"utf8")) as HolderV1;}catch{return undefined;}};

const livingV1=(row:HolderV1|undefined):boolean=>row!==undefined&&processStartV1(row.pid)===row.started;

/** 🧾️ Where the measured peaks are kept, by the set of stages: megabytes and how many scripts were in it. */
export const TYPE_CHECK_PEAKS_V1="type-check-stage.peaks.json";
type PeakV1=Readonly<{megabytes:number;scripts:number}>;
const scriptsV1=(folders:readonly string[]):number=>folders.reduce((sum,folder)=>{try{return sum+Object.keys((JSON.parse(readFileSync(join(folder,"stage.json"),"utf8")) as {bases:object}).bases).filter(path=>/\.[cm]?[jt]sx?$/u.test(path)).length;}catch{return sum;}},0);
const setOfV1=(folders:readonly string[]):string=>folders.map(folder=>folder.replace(/\/+$/u,"").split("/").at(-1)!).sort().join(" ");
const peaksV1=(file:string):Record<string,PeakV1>=>{try{return JSON.parse(readFileSync(file,"utf8")) as Record<string,PeakV1>;}catch{return {};}};

/** 📐️ The megabytes to book for a set of stages never measured: by its scripts, because data files, Rust and Python cost the compiler nothing (measured: 8 sets of 5 to 21 checked scripts 0.8 to 2.5 GB, 47 scripts with 374 importers 4.6 GB, 205 files with 767 importers 6.0 GB with everything the run starts). A stage that cannot be read counts as small; the check itself says what is wrong with it. */
export function bookedMegabytesV1(folders:readonly string[]):number{
 const scripts=scriptsV1(folders);
 return scripts>100?7168:scripts>30?TYPE_CHECK_MEGABYTES_V1:3584;
}

/** 📏️ The megabytes to book: the last peak of the same set of stages with half of it and 256 MB on top (measured: the same set 2277 and 3199 MB in two runs), at least 1536, as long as the set has not grown by more than a fifth; else what its size says. Never more than that. */
export function neededMegabytesV1(file:string,folders:readonly string[]):number{
 const first=bookedMegabytesV1(folders),peak=peaksV1(file)[setOfV1(folders)];
 return peak===undefined||scriptsV1(folders)>peak.scripts*1.2?first:Math.min(Math.max(first,7168),Math.max(1536,Math.ceil((peak.megabytes*1.5+256)/64)*64));
}

/** 📝️ Keeps the peak of a finished check for the next one of the same set; the newest 200 sets are kept. */
export function keepPeakV1(file:string,folders:readonly string[],megabytes:number):void{
 const name=setOfV1(folders),{[name]:_,...others}=peaksV1(file),rows=[...Object.entries(others),[name,{megabytes,scripts:scriptsV1(folders)}] as const].slice(-200);
 try{writeFileSync(file+"."+process.pid,JSON.stringify(Object.fromEntries(rows)));renameSync(file+"."+process.pid,file);}catch{}
}

/** 📋️ The place of a check in the short list of stages that go first, from 1; `undefined` when one of its stages is not in it. The list is a JSON array of stage names, set by whoever orders the landings; without a readable list there is none. */
export function listedRankV1(list:string,stages:readonly string[]):number|undefined{
 try{
  const first=JSON.parse(readFileSync(list,"utf8")) as readonly string[],places=stages.map(stage=>first.indexOf(stage.replace(/\/+$/u,"").split("/").at(-1)!)+1);
  return places.length&&places.every(Boolean)?Math.max(...places):undefined;
 }catch{return undefined;}
}

/** 🎰️ Whether this process runs inside a slot of the hub queue: one of the processes above it holds one. Such a check goes before the others, because while it waits it blocks two lines. */
export function insideHubSlotV1(slots:string,pid=process.pid):boolean{
 try{
  const holders=new Set(readdirSync(slots).filter(name=>/^slot-\d+$/u.test(name)).map(name=>holderOf(join(slots,name))?.pid).filter(Boolean)),above=new Map(execFileSync("ps",["-Ao","pid=,ppid="],{encoding:"utf8"}).trim().split("\n").map(row=>row.trim().split(/\s+/u).map(Number) as [number,number]));
  for(let at:number|undefined=pid,steps=0;at&&at>1&&steps<64;at=above.get(at),steps++)if(holders.has(at))return true;
 }catch{}
 return false;
}

/** 🎟️ The waiting ones in the order they came, those of the short list first, then those inside a hub slot, one file each, named by arrival and process. */
const waitingV1=(line:string):string[]=>{try{return readdirSync(line).filter(name=>name.endsWith(".json")).sort();}catch{return [];}};

/** 🫀️ Whether a process of this number runs; only for the number that is shown. */
const runsV1=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return (error as {code?:string}).code==="EPERM";}};

/** 🥇️ The oldest one still alive that came before `mine`; tickets of gone processes are removed on the way. The holder is not waiting any more. */
function aheadV1(line:string,mine:string):HolderV1|undefined{
 for(const name of waitingV1(line)){
  if(name>=mine)return undefined;
  const row=holderOf(join(line,name));
  if(livingV1(row))return row;
  rmSync(join(line,name),{force:true});
 }
 return undefined;
}

/** 🔒️ Takes the lock if nobody alive holds it and nobody alive came earlier. A short folder lock keeps two waiters from both removing a stale file and one removing the other's fresh one. */
function taken(file:string,pid:number,line:string,mine:string):HolderV1|undefined{
 const turn=file+".turn";
 try{mkdirSync(turn);}catch{try{if(Date.now()-statSync(turn).mtimeMs>30000)rmdirSync(turn);}catch{}return holderOf(file)??{pid:0,started:"",since:"a moment ago"};}
 try{
  const held=holderOf(file);
  if(livingV1(held))return held;
  const ahead=aheadV1(line,mine);
  if(ahead!==undefined)return ahead;
  writeFileSync(file,JSON.stringify({pid,started:processStartV1(pid)!,since:new Date().toTimeString().slice(0,8)} satisfies HolderV1));
  return undefined;
 }finally{rmdirSync(turn);}
}

/** 🎫️ The name of a ticket: the short list first, then whoever the landings let go first (`HUB_SLOT_FIRST=1`), then those inside a hub slot, then the others as they came. */
export const ticketV1=(ports:Pick<GuardPortsV1,"rank"|"slot"|"environment">,pid:number,nowMs=Date.now()):string=>`${String(ports.rank??(ports.environment.HUB_SLOT_FIRST==="1"?500:ports.slot?999:nowMs)).padStart(15,"0")}-${String(process.hrtime.bigint()).padStart(20,"0")}-${pid}.json`;

/** 🤲️ The one that goes before the holder `pid` while that one still waits for its memory: then the holder gives the place back. `undefined` when it has the memory, or nobody goes before it. */
export function givesWayV1(folder:string,pid:number):Readonly<{pid:number}>|undefined{
 const held=holderOf(join(folder,TYPE_CHECK_LOCK_V1));
 return held?.pid===pid&&held.asking!==undefined?aheadV1(join(folder,TYPE_CHECK_WAITING_V1),held.asking):undefined;
}

/** 📝️ Writes into the lock of `pid` that it waits for memory under `ticket`, or, without one, that it has it. */
export function asksV1(folder:string,pid:number,ticket?:string):void{
 const file=join(folder,TYPE_CHECK_LOCK_V1),held=holderOf(file);
 if(held?.pid!==pid)return;
 writeFileSync(file+"."+process.pid,JSON.stringify({pid:held.pid,started:held.started,since:held.since,...ticket===undefined?{}:{asking:ticket}} satisfies HolderV1));renameSync(file+"."+process.pid,file);
}

/** 🚦️ Waits out a quiet hub, then takes the one lock of the machine; answers the release. A run whose starter holds the lock shares it. An interrupt or an exit frees it. */
export async function holdTypeCheckV1(ports:GuardPortsV1,quiet:string):Promise<()=>void>{
 const file=join(ports.folder,TYPE_CHECK_LOCK_V1),pid=ports.pid??process.pid,starter=Number(ports.environment.TYPE_CHECK_STAGE_LOCK??0);
 mkdirSync(ports.folder,{recursive:true});
 if(starter&&holderOf(file)?.pid===starter&&processStartV1(starter)===holderOf(file)?.started)return ()=>{};
 const line=join(ports.folder,TYPE_CHECK_WAITING_V1),started=processStartV1(pid)!,mine=ports.ticket??ticketV1(ports,pid);
 mkdirSync(line,{recursive:true});writeFileSync(join(line,mine),JSON.stringify({pid,started,since:new Date().toTimeString().slice(0,8)} satisfies HolderV1));
 const leave=():void=>{rmSync(join(line,mine),{force:true});process.off("exit",leave);for(const signal of SIGNALS)process.off(signal,quit);},quit=():void=>{leave();process.exit(130);};
 process.on("exit",leave);for(const signal of SIGNALS)process.on(signal,quit);
 let saidQuiet=false,saidBusy=0;
 for(;;){
  if(ports.environment.HUB_SLOT_QUIET_OK!=="1"&&existsSync(quiet)){
   if(!saidQuiet)ports.say("waiting while the hub is quiet ("+quiet+") / wartet, solange der Hub ruhen soll");
   saidQuiet=true;await ports.sleep(5000);continue;
  }
  const held=taken(file,pid,line,mine);
  if(held===undefined)break;
  if(held.pid&&saidBusy!==held.pid){
   const place=waitingV1(line).filter(name=>name<mine&&runsV1(Number(name.split("-").at(-1)!.split(".")[0]))&&!name.endsWith(`-${held.pid}.json`)).length+1;
   ports.say(`another type check runs, pid ${held.pid}, since ${held.since}; place ${place} in the line / eine andere Typprüfung läuft, pid ${held.pid}, seit ${held.since}; Platz ${place} in der Reihe`);saidBusy=held.pid;}
  await ports.sleep(2000);
 }
 const release=():void=>{if(holderOf(file)?.pid===pid)rmSync(file,{force:true});process.off("exit",release);for(const signal of SIGNALS)process.off(signal,stop);};
 const stop=():void=>{release();process.exit(130);};
 process.on("exit",release);for(const signal of SIGNALS)process.on(signal,stop);
 leave();
 return release;
}
const SIGNALS=["SIGINT","SIGTERM","SIGHUP"] as const;

/** 🚪️ Returns only in a process that may check: niced, alone and under a grant. Without a grant it takes the lock, starts itself again under `repo capacity run` and ends with that run's exit code. As long as that run waits for memory, the place goes to whoever comes first in the line; this one then waits again under its old ticket. A run that ended without an answer of its own (stopped for memory, for instance) is repeated once with the most. */
export async function enterTypeCheckV1(script:string,argv:readonly string[],root:string):Promise<void>{
 try{if(getPriority()<10)setPriority(10);}catch{}
 const say=(line:string):void=>console.log(line),sleep=(milliseconds:number):Promise<void>=>new Promise(done=>setTimeout(done,milliseconds)),shared=join(homedir(),".local/share/semio"),stages=argv.filter((word,at)=>!word.startsWith("--")&&!["--json","--beneath","--absent"].includes(argv[at-1]??"")),folders=stages.map(stage=>isAbsolute(stage)||existsSync(join(stage,"stage.json"))?stage:join(shared,stage));
 let megabytes=Number(process.env.TYPE_CHECK_STAGE_MEASURED_MB)||neededMegabytesV1(join(shared,TYPE_CHECK_PEAKS_V1),folders);
 const starter=Number(process.env.TYPE_CHECK_STAGE_LOCK??0),rank=listedRankV1(join(shared,TYPE_CHECK_FIRST_V1),stages),slot=insideHubSlotV1(join(shared,"hub-slots")),ticket=ticketV1({rank,slot,environment:process.env},process.pid);
 for(;;){
  const release=await holdTypeCheckV1({folder:shared,environment:process.env,say,rank,slot,ticket,sleep},join(shared,"hub-slots","quiet"));
  if(grantedMegabytesV1(process.env)>=megabytes){if(starter)asksV1(shared,starter);return;}
  if(starter){say(`no memory grant of ${megabytes} MB although started under \`repo capacity run\`; nothing was checked / keine Speicherzusage, nichts geprüft`);process.exit(2);}
  say(`no memory grant: starting again through repo capacity run --memory=${megabytes} / ohne Speicherzusage: Neustart über repo capacity run`);
  asksV1(shared,process.pid,ticket);
  const child=spawn("repo",["capacity","run",`--memory=${megabytes}`,"--","node","--max-old-space-size=8192",script,...argv],{stdio:"inherit",shell:process.platform==="win32",env:{...process.env,SEMIO_REPO_SELF_REINSTALL:"off",SEMIO_WORKSPACE_ROOT:root,TYPE_CHECK_STAGE_LOCK:String(process.pid),TYPE_CHECK_STAGE_MEASURED_MB:String(megabytes)}});
  const end=():void=>{child.kill();};process.on("exit",end);
  let code:number|undefined,first:Readonly<{pid:number}>|undefined;
  child.once("error",error=>{say("repo could not be started: "+error.message);code=2;});child.once("exit",status=>{code=status??130;});
  while(code===undefined){await sleep(1000);if(first===undefined&&code===undefined&&(first=givesWayV1(shared,process.pid))!==undefined){say(`gives its place to pid ${first.pid}, which goes first, because the memory is not there yet / gibt den Platz an pid ${first.pid} ab, die Vorrang hat, weil der Speicher noch fehlt`);child.kill();}}
  process.off("exit",end);
  if(first===undefined&&(code<=6||megabytes>=7168))process.exit(code);
  if(first===undefined){say(`ended with ${code} under ${megabytes} MB without an answer: once more with 7168 MB / endete mit ${code} unter ${megabytes} MB ohne Antwort: noch einmal mit 7168 MB`);megabytes=7168;}
  release();
 }
}
