import {spawnSync} from "node:child_process";
import {mkdirSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname} from "node:path";
import {machinePathV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {hostPriorityOrderV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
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
