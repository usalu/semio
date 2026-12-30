import {spawnSync} from "node:child_process";
import {lstatSync,readFileSync,readdirSync} from "node:fs";
import {join} from "node:path";
import {leaseHolderOfV1} from "../../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🧭️order/🟦️.ts";
import {nativeStorageMappingResourceV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔒️mapping/🟦️.ts";
import {nativeImageRootV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import {type HostCommitmentHolderV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/🚧️refusal.ts";
import {readProcessStartV1} from "../../../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {systemWindowsMemoryPortV1} from "../../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🪟️native-memory/🟦️.ts";
import {compilerStoreLockOwnerV1,compilerStoreProcessAliveV1} from "./🔒️usage.ts";
import {compilerImageMountedV1} from "./🩻️image.ts";

const OPEN_FILE_SCAN_MILLISECONDS=60000;

/** 🗃️ The `lsof` arguments naming the processes with a file open in a compiler image directory. A mounted image is asked as a filesystem (`+f --` on its mount root): a directory scan (`+D`) stops at the mount boundary and would name nobody while compilers hold the whole store open. Pure and language-agnostic.
 * @see ../🧪️tests/open-files.json
 * @see https://lsof.readthedocs.io/en/latest/manpage/ */
export function compilerOpenFileArgumentsV1(directory:string,mounted:boolean):readonly string[]{
 return mounted?["-F","pc","+f","--",nativeImageRootV1(directory)]:["-F","pc","+D",directory];
}

/** 🔌️ Where a leftover is observed to be held: the holders of the lease resources (registry, queue ticket or open lease database), the live lane locks below it, the processes with a file open in it, and what a pid runs since when; a pid without a process answer is gone. */
export type CompilerHolderPortsV1=Readonly<{leases:(leaseDirectory:string,directory:string)=>readonly Readonly<{resource:string;pid:number}>[];locks:(directory:string)=>readonly number[];open:(directory:string)=>readonly number[];process:(pid:number)=>Readonly<{command:string;ageSeconds:number}>|undefined}>;

const holderResourcesV1=(directory:string):readonly string[]=>["native-fixed-image:"+directory,nativeStorageMappingResourceV1(nativeImageRootV1(directory))];

/** 🕵️ The processes that really hold a leftover compiler image, by pid: each live process once with every source that observed it, the image and storage mapping leases, the lane locks (`m/u/k/lane-*.lock` carry the pid of the cargo launch) and the files open below it. Pure over its ports.
 * @see ../🧪️tests/holders.test.ts */
export function compilerLeftoverHoldersV1(leaseDirectory:string,directory:string,ports:CompilerHolderPortsV1=realHolderPortsV1):readonly HostCommitmentHolderV1[]{
 const resources=new Set(holderResourcesV1(directory)),found=new Map<number,Set<HostCommitmentHolderV1["sources"][number]>>();
 const add=(pid:number,source:HostCommitmentHolderV1["sources"][number]):void=>{found.set(pid,(found.get(pid)??new Set()).add(source));};
 for(const holder of ports.leases(leaseDirectory,directory))if(resources.has(holder.resource))add(holder.pid,"lease");
 for(const pid of ports.locks(directory))add(pid,"lane");
 for(const pid of ports.open(directory))add(pid,"open");
 return Object.freeze([...found].sort(([left],[right])=>left-right).flatMap(([pid,sources])=>{const observed=ports.process(pid);return observed===undefined?[]:[Object.freeze({pid,...observed,sources:Object.freeze([...sources])})];}));
}

const commandOfProcessV1=(pid:number):string|undefined=>{
 if(process.platform==="win32"){const table=systemWindowsMemoryPortV1().processes(),row=table.known?table.rows.find(candidate=>candidate.pid===pid):undefined;return row?.commandLine??row?.name;}
 const result=spawnSync("ps",["-ww","-p",String(pid),"-o","command="],{encoding:"utf8",timeout:OPEN_FILE_SCAN_MILLISECONDS});
 return result.error?undefined:result.stdout.trim()||undefined;
};

/** 🔌️ The real observations; every failing probe names nobody. */
export const realHolderPortsV1:CompilerHolderPortsV1=Object.freeze({
 leases:(leaseDirectory,directory)=>holderResourcesV1(directory).flatMap(resource=>{try{const holder=leaseHolderOfV1(leaseDirectory,resource,"exclusive");return holder===undefined?[]:[{resource,pid:holder.pid}];}catch{return [];}}),
 locks:directory=>{
  const locks=join(directory,"m","u","k"),pids:number[]=[];
  try{
   for(const name of readdirSync(locks).filter(entry=>entry.endsWith(".lock"))){
    try{const {pid,startMs}=JSON.parse(readFileSync(join(locks,name),"utf8")) as {pid?:unknown;startMs?:unknown};if(typeof pid==="number"&&compilerStoreLockOwnerV1(pid,typeof startMs==="number"?startMs:undefined))pids.push(pid);}catch{}
   }
  }catch{}
  return pids;
 },
 open:directory=>{
  if(process.platform==="win32"||lstatSync(directory,{throwIfNoEntry:false})===undefined)return [];
  const result=spawnSync("lsof",[...compilerOpenFileArgumentsV1(directory,compilerImageMountedV1(directory))],{encoding:"utf8",timeout:OPEN_FILE_SCAN_MILLISECONDS});
  if(result.error||result.signal)return [];
  return result.stdout.split("\n").filter(line=>/^p\d+$/u.test(line)).map(line=>Number(line.slice(1)));
 },
 process:pid=>{
  if(!compilerStoreProcessAliveV1(pid))return undefined;
  const started=readProcessStartV1(pid);
  if(started==="gone")return undefined;
  return {command:commandOfProcessV1(pid)??"unknown",ageSeconds:typeof started==="number"?Math.max(0,Math.floor((Date.now()-started)/1000)):0};
 }
});
