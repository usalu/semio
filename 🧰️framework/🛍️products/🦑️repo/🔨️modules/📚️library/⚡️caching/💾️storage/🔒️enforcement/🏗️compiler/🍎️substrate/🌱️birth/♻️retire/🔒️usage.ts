import {spawnSync} from "node:child_process";
import {lstatSync,readFileSync,readdirSync,realpathSync} from "node:fs";
import {join} from "node:path";
import {readProcessStartV1} from "../../../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";

const LOCK_START_TOLERANCE_MILLISECONDS=2000;

/** 🔒️ Whether a process of this machine is alive: a signal-less probe, a refused probe counts as alive. */
export function compilerStoreProcessAliveV1(pid:number):boolean{
 try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}
}

/** 🪪️ Whether the process that wrote a lock still runs: the pid is alive and, when the lock records its start, was started then, so a pid the system gave to another process since does not hold the store. An unreadable start counts as the owner. */
export function compilerStoreLockOwnerV1(pid:number,startMs?:number,alive:(pid:number)=>boolean=compilerStoreProcessAliveV1,started:(pid:number)=>number|"gone"|"unknown"=readProcessStartV1):boolean{
 if(!alive(pid))return false;
 if(startMs===undefined)return true;
 const actual=started(pid);
 return actual==="unknown"||actual!=="gone"&&Math.abs(actual-startMs)<=LOCK_START_TOLERANCE_MILLISECONDS;
}

/** 🔭️ Names the processes that hold an anchor-less compiler store: a live owner of one of its locks (`m/u/k/*.lock` carries the pid and start of its writer) or any process with a file open below it. An uncertain answer (an unreadable lock, no `lsof`, a timeout) counts as in use, so a store is never moved or removed under a writer. */
export function compilerStoreInUseV1(directory:string,owner:(pid:number,startMs?:number)=>boolean=compilerStoreLockOwnerV1,holders:(directory:string)=>boolean|undefined=openHoldersV1):boolean{
 const locks=join(directory,"m","u","k");
 let names:string[]=[];
 try{names=readdirSync(locks).filter(name=>name.endsWith(".lock"));}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")return true;}
 for(const name of names){
  try{
   const {pid,startMs}=JSON.parse(readFileSync(join(locks,name),"utf8")) as {pid?:unknown;startMs?:unknown};
   if(typeof pid!=="number"||owner(pid,typeof startMs==="number"?startMs:undefined))return true;
  }catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")return true;}
 }
 return holders(directory)!==false;
}

/** 🗂️ Whether the `lsof -F pn` table names a file at or below the directory; `lsof` prints bytes outside ASCII as `\\xNN`. Pure.
 * @see https://lsof.readthedocs.io/en/latest/manpage/ */
export function openTableNamesV1(table:string,directory:string):boolean{
 const escaped=[...Buffer.from(directory,"utf8")].map(byte=>byte<128?String.fromCharCode(byte):"\\x"+byte.toString(16).padStart(2,"0")).join("");
 return table.split("\n").some(line=>line.startsWith("n")&&[directory,escaped].some(root=>line===`n${root}`||line.startsWith(`n${root}/`)));
}

/** 📂️ Asks the operating system for its open files once and looks for the directory, instead of walking a store of many files: `false` when none lies below it, `true` when some, `undefined` when it cannot tell. */
export function openHoldersV1(directory:string):boolean|undefined{
 if(lstatSync(directory,{throwIfNoEntry:false})===undefined)return false;
 const result=spawnSync("lsof",["-n","-P","-w","-F","pn"],{encoding:"utf8",timeout:60000,maxBuffer:268435456});
 if(result.error||result.signal||!result.stdout.includes("\n"))return undefined;
 return openTableNamesV1(result.stdout,realpathSync(directory));
}
