import {spawnSync} from "node:child_process";
import {lstatSync,readFileSync,readdirSync} from "node:fs";
import {join} from "node:path";
import {leaseHolderOfV1} from "../../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🧭️order/🟦️.ts";
import {nativeStorageMappingResourceV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔒️mapping/🟦️.ts";
import {nativeImageRootV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import {HOST_COMMITMENT_HOLDERS_V1,type HostCommitmentHolderV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/🚧️refusal.ts";
import {compilerStoreProcessAliveV1} from "./🔒️usage.ts";
import {compilerImageMountedV1} from "./🩻️image.ts";

const OPEN_FILE_SCAN_MILLISECONDS=60000;

/** 🗃️ The `lsof` arguments naming the processes with a file open in a compiler image directory. A mounted image is asked as a filesystem (`+f --` on its mount root): a directory scan (`+D`) stops at the mount boundary and would name nobody while compilers hold the whole store open. Pure and language-agnostic.
 * @see ../🧪️tests/open-files.json
 * @see https://lsof.readthedocs.io/en/latest/manpage/ */
export function compilerOpenFileArgumentsV1(directory:string,mounted:boolean):readonly string[]{
 return mounted?["-F","pc","+f","--",nativeImageRootV1(directory)]:["-F","pc","+D",directory];
}

/** 🔌️ Where a leftover is observed to be held: the holder of a lease resource (registry, queue ticket or open lease database), the live lane locks below it, the processes with a file open in it, whether a pid lives, and the clock. */
export type CompilerHolderPortsV1=Readonly<{lease:(leaseDirectory:string,resource:string)=>Readonly<{pid:number;command?:string;heldSeconds?:number}>|undefined;laneLocks:(directory:string)=>readonly Readonly<{pid:number;seconds:number}>[];openFiles:(directory:string)=>readonly Readonly<{pid:number;command?:string}>[];alive:(pid:number)=>boolean}>;

/** 🕵️ The processes that really hold a leftover compiler image, in the order a dev acts on them: the image lease, the storage mapping lease, the lane locks (`m/u/k/lane-*.lock` carry the pid of the cargo launch) and every process with a file open below it; one entry per live pid, at most the declared maximum. Pure over its ports.
 * @see ../🧪️tests/holders.json */
export function compilerLeftoverHoldersV1(leaseDirectory:string,directory:string,ports:CompilerHolderPortsV1=realHolderPortsV1):readonly HostCommitmentHolderV1[]{
 const found=new Map<number,HostCommitmentHolderV1>(),add=(holder:HostCommitmentHolderV1):void=>{if(!found.has(holder.pid)&&ports.alive(holder.pid))found.set(holder.pid,Object.freeze(holder));};
 for(const [role,resource] of [["image-lease","native-fixed-image:"+directory],["mapping-lease",nativeStorageMappingResourceV1(nativeImageRootV1(directory))]] as const){
  const holder=ports.lease(leaseDirectory,resource);
  if(holder!==undefined)add({pid:holder.pid,role,...holder.command===undefined?{}:{command:holder.command},...holder.heldSeconds===undefined?{}:{seconds:holder.heldSeconds}});
 }
 for(const lock of ports.laneLocks(directory))add({pid:lock.pid,role:"lane-lock",seconds:lock.seconds});
 for(const file of ports.openFiles(directory))add({pid:file.pid,role:"open-file",...file.command===undefined?{}:{command:file.command}});
 return Object.freeze([...found.values()].slice(0,HOST_COMMITMENT_HOLDERS_V1.maximumHolders));
}

/** 🔌️ The real observations; every failing probe names nobody. */
export const realHolderPortsV1:CompilerHolderPortsV1=Object.freeze({
 lease:(leaseDirectory,resource)=>{try{return leaseHolderOfV1(leaseDirectory,resource,"exclusive");}catch{return undefined;}},
 laneLocks:directory=>{
  const locks=join(directory,"m","u","k"),rows:{pid:number;seconds:number}[]=[];
  try{
   for(const name of readdirSync(locks).filter(entry=>entry.endsWith(".lock"))){
    try{const pid=(JSON.parse(readFileSync(join(locks,name),"utf8")) as {pid?:unknown}).pid;if(typeof pid==="number")rows.push({pid,seconds:Math.max(0,Math.floor((Date.now()-lstatSync(join(locks,name)).mtimeMs)/1000))});}catch{}
   }
  }catch{}
  return rows;
 },
 openFiles:directory=>{
  if(process.platform==="win32"||lstatSync(directory,{throwIfNoEntry:false})===undefined)return [];
  const result=spawnSync("lsof",[...compilerOpenFileArgumentsV1(directory,compilerImageMountedV1(directory))],{encoding:"utf8",timeout:OPEN_FILE_SCAN_MILLISECONDS});
  if(result.error||result.signal)return [];
  const rows:{pid:number;command?:string}[]=[];
  for(const line of result.stdout.split("\n")){
   if(/^p\d+$/u.test(line))rows.push({pid:Number(line.slice(1))});
   else if(line.startsWith("c")&&rows.length>0)rows[rows.length-1]={...rows[rows.length-1]!,command:line.slice(1)};
  }
  return rows;
 },
 alive:compilerStoreProcessAliveV1
});
