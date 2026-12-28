/** 🚦️ What `type-check-stage.ts` holds before it checks, in this order: the hub is not quiet, it is the only type check of the machine, and it runs niced under a memory grant. */
import {execFileSync,spawn} from "node:child_process";
import {existsSync,mkdirSync,readdirSync,readFileSync,rmdirSync,rmSync,statSync,writeFileSync} from "node:fs";
import {homedir,setPriority,getPriority} from "node:os";
import {isAbsolute,join} from "node:path";

export const TYPE_CHECK_LOCK_V1="type-check-stage.lock";
export const TYPE_CHECK_WAITING_V1="type-check-stage.waiting";
export const TYPE_CHECK_FIRST_V1="type-check-stage.first.json";
export const TYPE_CHECK_MEGABYTES_V1=5120;
export type GuardPortsV1=Readonly<{folder:string;environment:Readonly<Record<string,string|undefined>>;say:(line:string)=>void;sleep:(milliseconds:number)=>Promise<void>;pid?:number;slot?:boolean;rank?:number}>;
type HolderV1={pid:number;started:string;since:string};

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

/** 📐️ The megabytes to book: the usual ones, and 7168 for more than 100 files in all (measured: 51 to 59 files up to 2.9 GB, 205 files with 767 importers 6.0 GB with everything the run starts). A stage that cannot be read counts as small; the check itself says what is wrong with it. */
export function bookedMegabytesV1(folders:readonly string[]):number{
 let files=0;
 for(const folder of folders)try{files+=Object.keys((JSON.parse(readFileSync(join(folder,"stage.json"),"utf8")) as {bases:object}).bases).length;}catch{}
 return files>100?7168:TYPE_CHECK_MEGABYTES_V1;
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

/** 🚦️ Waits out a quiet hub, then takes the one lock of the machine; answers the release. A run whose starter holds the lock shares it. An interrupt or an exit frees it. */
export async function holdTypeCheckV1(ports:GuardPortsV1,quiet:string):Promise<()=>void>{
 const file=join(ports.folder,TYPE_CHECK_LOCK_V1),pid=ports.pid??process.pid,starter=Number(ports.environment.TYPE_CHECK_STAGE_LOCK??0);
 mkdirSync(ports.folder,{recursive:true});
 if(starter&&holderOf(file)?.pid===starter&&processStartV1(starter)===holderOf(file)?.started)return ()=>{};
 const line=join(ports.folder,TYPE_CHECK_WAITING_V1),started=processStartV1(pid)!,mine=`${String(ports.rank??(ports.slot?999:Date.now())).padStart(15,"0")}-${String(process.hrtime.bigint()).padStart(20,"0")}-${pid}.json`;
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

/** 🚪️ Returns only in a process that may check: niced, alone and under a grant. Without a grant it takes the lock, starts itself again under `repo capacity run` and ends with that run's exit code. */
export async function enterTypeCheckV1(script:string,argv:readonly string[],root:string):Promise<void>{
 try{if(getPriority()<10)setPriority(10);}catch{}
 const say=(line:string):void=>console.log(line),shared=join(homedir(),".local/share/semio"),stages=argv.filter((word,at)=>!word.startsWith("--")&&!["--json","--beneath","--absent"].includes(argv[at-1]??"")),megabytes=bookedMegabytesV1(stages.map(stage=>isAbsolute(stage)||existsSync(join(stage,"stage.json"))?stage:join(shared,stage)));
 await holdTypeCheckV1({folder:shared,environment:process.env,say,rank:listedRankV1(join(shared,TYPE_CHECK_FIRST_V1),stages),slot:insideHubSlotV1(join(shared,"hub-slots")),sleep:milliseconds=>new Promise(done=>setTimeout(done,milliseconds))},join(shared,"hub-slots","quiet"));
 if(grantedMegabytesV1(process.env)>=megabytes)return;
 if(process.env.TYPE_CHECK_STAGE_LOCK){say(`no memory grant of ${megabytes} MB although started under \`repo capacity run\`; nothing was checked / keine Speicherzusage, nichts geprüft`);process.exit(2);}
 say(`no memory grant: starting again through repo capacity run --memory=${megabytes} / ohne Speicherzusage: Neustart über repo capacity run`);
 const child=spawn("repo",["capacity","run",`--memory=${megabytes}`,"--","node","--max-old-space-size=8192",script,...argv],{stdio:"inherit",shell:process.platform==="win32",env:{...process.env,SEMIO_REPO_SELF_REINSTALL:"off",SEMIO_WORKSPACE_ROOT:root,TYPE_CHECK_STAGE_LOCK:String(process.pid)}});
 process.on("exit",()=>{child.kill();});
 const code=await new Promise<number>(done=>{child.once("error",error=>{say("repo could not be started: "+error.message);done(2);});child.once("exit",status=>done(status??130));});
 process.exit(code);
}
