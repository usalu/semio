import {spawnSync} from "node:child_process";
import {closeSync,constants,fstatSync,lstatSync,mkdirSync,openSync,readFileSync,readSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname} from "node:path";
import {machinePathV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {hostPriorityOrderV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const;
/** ⏸️ The declared yield policy (`./🧬️schema/🔣️.json`). */
export const RELEASE_YIELD_POLICY_V1=Object.freeze({...policy});

/** 📃️ The command lines of every process of the machine (`ps` on Linux and macOS; none on Windows, where no list is read). */
export function processCommandsV1():readonly string[]{
 if(process.platform==="win32")return[];
 const rows=spawnSync("ps",["-A","-o","args="],{encoding:"utf8"});
 return rows.status===0?rows.stdout.split("\n"):[];
}

/** ⏸️ Whether background automation yields to the build that runs on the machine: a command line that names a release build (`releaseBuildPatterns`) and a class of that build served before the class of the automation in the one priority table of the machine (`hostPriorityOrderV1`, the table of the capacity gate and the scheduler). A pure function of the command lines and the table.
 * @see ./🧪️tests/🟦️.ts */
export function yieldsToReleaseBuildV1(commands:readonly string[],order:(name:string)=>number=hostPriorityOrderV1):boolean{
 if(order(policy.releaseBuildClass)>=order(policy.automationClass))return false;
 const patterns=policy.releaseBuildPatterns.map(pattern=>new RegExp(pattern,"u"));
 return commands.some(line=>patterns.some(pattern=>pattern.test(line.trim())));
}

let seen:{atMs:number;value:boolean}|undefined;
/** ⏸️ Whether a release build runs on this machine now, read from the process list at most every `processListMaximumAgeMilliseconds` (the loops of the automation ask often; one `ps` serves them all). */
export function releaseBuildRunningV1(now:number=Date.now(),commands:()=>readonly string[]=processCommandsV1):boolean{
 if(seen===undefined||now-seen.atMs>=policy.processListMaximumAgeMilliseconds||now<seen.atMs)seen={atMs:now,value:yieldsToReleaseBuildV1(commands())};
 return seen.value;
}

/** 🧹️ Forgets the last reading of the process list (tests). */
export function forgetReleaseBuildReadingV1():void{seen=undefined;}

/** 📍️ Where the agent of this machine says how many actions its worker executes (`workerExecuting.file` of the policy, below the machine state of the checkout). */
export const workerExecutingPathV1=(root:string):string=>machinePathV1(root,".cache","f",policy.workerExecuting.file);

/** 👷️ The agent says that its worker executes `running` actions (its own process, the time), or removes the file when it executes none; the write is atomic (a reader sees the old or the new row). */
export function writeWorkerExecutingV1(root:string,running:number,now:number=Date.now(),pid:number=process.pid):void{
 const path=workerExecutingPathV1(root);
 try{
  if(running<=0){rmSync(path,{force:true});return;}
  mkdirSync(dirname(path),{recursive:true});
  const temporary=`${path}.${pid}`;writeFileSync(temporary,JSON.stringify({version:1,pid,running,updatedMs:now}));renameSync(temporary,path);
 }catch{}
}

/** 🏗️ Whether the worker of this machine executes an action now: the row is fresher than `workerExecuting.staleMilliseconds`, names a running count above zero and a process that lives. The readiness loop yields to it the way it yields to a release build: a stage that competes with a remote build for memory and disk makes the build lose its worker. A pure function of the row, the clock and the liveness check.
 * @see ./🧪️tests/🟦️.ts */
export function workerExecutingV1(root:string,now:number=Date.now(),alive:(pid:number)=>boolean=pid=>{try{process.kill(pid,0);return true;}catch{return false;}}):boolean{
 try{
  const row=JSON.parse(readFileSync(workerExecutingPathV1(root),"utf8")) as {version?:number;pid?:number;running?:number;updatedMs?:number};
  return row.version===1&&typeof row.pid==="number"&&typeof row.running==="number"&&typeof row.updatedMs==="number"&&row.running>0&&now-row.updatedMs>=0&&now-row.updatedMs<=policy.workerExecuting.staleMilliseconds&&alive(row.pid);
 }catch{return false;}
}

/** 📣️ What the scheduler says a worker is wanted for: remote operations queued for it or pinned to it and the declines for lack of room within the window of the scheduler (`Demand` of the remote execution schema). */
export type RemoteDemandV1=Readonly<{queued:number;pinned:number;declined:number}>;

type DemandRowV1=RemoteDemandV1&Readonly<{version:1;pid:number;updatedMs:number}>;

function isDemandRowV1(row:unknown):row is DemandRowV1{
 return validateJsonSchemaSubset({$ref:"#/definitions/DemandRow"},row,schema).length===0;
}

/** 📍️ Where the agent keeps the last demand the scheduler told it (`demand.file` of the policy, below the machine state of the checkout). */
export const remoteDemandPathV1=(root:string):string=>machinePathV1(root,".cache","f",policy.demand.file);

/** 📣️ The agent keeps the demand the heartbeat answer carried, or removes the file when the answer carried none; the write is atomic. */
export function writeRemoteDemandV1(root:string,demand:RemoteDemandV1|undefined,now:number=Date.now(),pid:number=process.pid):void{
 const path=remoteDemandPathV1(root);
 try{
  if(demand===undefined){rmSync(path,{force:true});return;}
  const row={version:1,pid,updatedMs:now,queued:demand.queued,pinned:demand.pinned,declined:demand.declined};
  if(!isDemandRowV1(row))return;
  if(row.queued+row.pinned+row.declined===0){rmSync(path,{force:true});return;}
  mkdirSync(dirname(path),{recursive:true});
  const temporary=`${path}.${pid}`;writeFileSync(temporary,JSON.stringify(row));renameSync(temporary,path);
 }catch{}
}

/** 🏗️ Whether a stage yields to the demand in `row`: the stage is heavy (`demand.heavyStages`), the row is fresher than `demand.staleMilliseconds`, from a living agent, and names a demand above zero. A pure function of the row, the stage, the clock and the liveness check.
 * @see ./🧪️tests/📣️demand/🟦️.ts */
export function demandYieldsV1(row:unknown,stage:string,now:number,alive:(pid:number)=>boolean):boolean{
 if(!policy.demand.heavyStages.includes(stage)||!isDemandRowV1(row))return false;
 return row.queued+row.pinned+row.declined>0&&now-row.updatedMs>=0&&now-row.updatedMs<=policy.demand.staleMilliseconds&&alive(row.pid);
}

/** 📌️ Whether the demand a stage yields to names this machine itself: an operation pinned to it is queued or was declined for lack of room. */
export function demandNamesV1(row:unknown,stage:string,now:number,alive:(pid:number)=>boolean):boolean{
 return demandYieldsV1(row,stage,now,alive)&&(row as DemandRowV1).pinned>0;
}

const demandAliveV1=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch{return false;}};

/** 📣️ Whether the heavy stage `stage` of this machine yields to the demand its agent last wrote (see {@link demandYieldsV1}). */
export function remoteDemandYieldsV1(root:string,stage:string,now:number=Date.now(),alive:(pid:number)=>boolean=demandAliveV1):boolean{
 return policy.demand.heavyStages.includes(stage)&&demandYieldsV1(readRemoteDemandV1(root),stage,now,alive);
}

/** 📌️ Whether the demand this machine's agent last wrote names this machine itself (see {@link demandNamesV1}). */
export function remoteDemandNamesV1(root:string,stage:string,now:number=Date.now(),alive:(pid:number)=>boolean=demandAliveV1):boolean{
 return policy.demand.heavyStages.includes(stage)&&demandNamesV1(readRemoteDemandV1(root),stage,now,alive);
}

/** 📖️ The demand row the agent last wrote, `undefined` when it is absent, too large, replaced while it is read or no JSON. */
function readRemoteDemandV1(root:string):unknown{
 let fd:number|undefined;
 try{
  const path=remoteDemandPathV1(root),limit=policy.demand.maximumBytes,entry=lstatSync(path,{bigint:true});
  if(!entry.isFile()||entry.size>limit)return undefined;
  fd=openSync(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0));
  const file=fstatSync(fd,{bigint:true});
  if(!file.isFile()||file.dev!==entry.dev||file.ino!==entry.ino||file.size!==entry.size)return undefined;
  const bytes=Buffer.alloc(Number(file.size)+1),length=readSync(fd,bytes,0,bytes.length,0);
  const current=fstatSync(fd,{bigint:true});
  return BigInt(length)===file.size&&current.size===file.size&&current.mtimeNs===file.mtimeNs?JSON.parse(bytes.toString("utf8",0,length)):undefined;
 }catch{return undefined;}
 finally{if(fd!==undefined)closeSync(fd);}
}
