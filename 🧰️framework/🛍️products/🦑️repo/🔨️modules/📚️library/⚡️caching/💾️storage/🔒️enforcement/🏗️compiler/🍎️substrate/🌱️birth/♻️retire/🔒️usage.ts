import {spawnSync} from "node:child_process";
import {lstatSync,readFileSync,readdirSync} from "node:fs";
import {join} from "node:path";

/** 🔒️ Whether a process of this machine is alive: a signal-less probe, a refused probe counts as alive. */
export function compilerStoreProcessAliveV1(pid:number):boolean{
 try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}
}

/** 🔭️ Names the processes that hold an anchor-less compiler store: a live owner of one of its lane locks (`m/u/k/lane-*.lock` carries the pid of the cargo launch) or any process with a file open below it. An uncertain answer (no `lsof`, a timeout) counts as in use, so a store is never moved or removed under a writer. */
export function compilerStoreInUseV1(directory:string,alive:(pid:number)=>boolean=compilerStoreProcessAliveV1,holders:(directory:string)=>boolean|undefined=openHoldersV1):boolean{
 const locks=join(directory,"m","u","k");
 let names:string[]=[];
 try{names=readdirSync(locks).filter(name=>name.endsWith(".lock"));}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")return true;}
 for(const name of names){
  try{const pid=(JSON.parse(readFileSync(join(locks,name),"utf8")) as {pid?:unknown}).pid;if(typeof pid!=="number"||alive(pid))return true;}catch{return true;}
 }
 return holders(directory)!==false;
}

/** 📂️ Asks the operating system for open files below the directory: `false` when none, `true` when some, `undefined` when it cannot tell. */
export function openHoldersV1(directory:string):boolean|undefined{
 if(lstatSync(directory,{throwIfNoEntry:false})===undefined)return false;
 const result=spawnSync("lsof",["-t","+D",directory],{encoding:"utf8",timeout:60000});
 if(result.error||result.signal)return undefined;
 if(result.status===0)return result.stdout.trim().length>0?true:undefined;
 return result.status===1&&result.stdout.trim().length===0&&result.stderr.trim().length===0?false:undefined;
}
