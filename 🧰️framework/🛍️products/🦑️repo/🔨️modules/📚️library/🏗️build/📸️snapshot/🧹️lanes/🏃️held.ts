import {spawnSync} from "node:child_process";
import {readdirSync,readlinkSync,realpathSync} from "node:fs";
import {resolve,sep} from "node:path";

/** 🏃️ The working directories of every running process the caller may see: `/proc/<pid>/cwd` on Linux, `lsof -d cwd` elsewhere; empty where neither is available (the per-lane lease then stays the only guard). Pure listing, language-agnostic.
 * @see snapshotFolderHeldV1 */
export function snapshotProcessDirectoriesV1():readonly string[]{
 if(process.platform==="win32")return [];
 if(process.platform==="linux"){
  try{return readdirSync("/proc").filter(name=>/^\d+$/u.test(name)).flatMap(name=>{try{return [readlinkSync(`/proc/${name}/cwd`)];}catch{return [];}});}catch{return [];}
 }
 const run=spawnSync("lsof",["-n","-P","-d","cwd","-F","n"],{encoding:"utf8",timeout:20000,maxBuffer:64*1024*1024,windowsHide:true});
 return run.stdout?run.stdout.split("\n").filter(line=>line.startsWith("n/")).map(line=>line.slice(1)):[];
}

/** 🔒️ A predicate that tells whether any running process works inside a folder (its working directory is the folder or below it, in either spelling), measured once for the whole pruning pass: a lane some command merely stands in holds no lease, yet removing it breaks that command.
 * @see ../🧹️lanes/🟦️.ts the pruning that skips such a lane */
export function snapshotFolderHeldV1(directories:readonly string[]=snapshotProcessDirectoriesV1()):(folder:string)=>boolean{
 return folder=>{
  const absolute=resolve(folder);let physical=absolute;
  try{physical=realpathSync(absolute);}catch{}
  return directories.some(directory=>[absolute,physical].some(root=>directory===root||directory.startsWith(root+sep)));
 };
}
