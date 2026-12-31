import {spawnSync} from "node:child_process";
import {askHoldersSyncV1,type HolderAnswerV1,type HolderQuestionV1} from "../../../../../../../../../../../🔨️modules/🏃️process/🔎️holder-census/🟦️.ts";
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

/** 🗃️ What the holder census is asked about a compiler image directory. A mounted image is asked as a filesystem (its mount root): a tree scan stops at the mount boundary and would name nobody while compilers run inside.
 * @see ../🧪️tests/open-files.json */
export function compilerOpenFileQuestionV1(directory:string,mounted:boolean):HolderQuestionV1{
 return mounted?{of:"mount",paths:[nativeImageRootV1(directory)]}:{of:"tree",paths:[directory]};
}

/** 🕵️ Who holds a leftover: the named holders, nobody, or unknown with the reason of the open-file census. */
export type CompilerLeftoverCensusV1=Readonly<{kind:"held";holders:readonly HostCommitmentHolderV1[]}|{kind:"free"}|Extract<HolderAnswerV1,{kind:"unknown"}>>;

/** 🔌️ Where a leftover is observed to be held: the holders of the asked lease resources (registry, queue ticket or open lease database), the live lane locks below it, the answer of the open-file census, and what a pid runs since when; a pid without a process answer is gone. */
export type CompilerHolderPortsV1=Readonly<{leases:(leaseDirectory:string,resources:readonly string[])=>readonly Readonly<{resource:string;pid:number}>[];locks:(directory:string)=>readonly number[];open:(directory:string)=>HolderAnswerV1;process:(pid:number)=>Readonly<{command:string;ageSeconds:number}>|undefined}>;

/** 🕵️ The processes that really hold a leftover compiler image, by pid: whoever holds its image or storage mapping lease, the lane locks (`m/u/k/lane-*.lock` carry the pid of the cargo launch) and every process with a file open below it; one entry per live pid with every source that names it. Pure over its ports. */
export function compilerLeftoverHoldersV1(leaseDirectory:string,directory:string,ports:CompilerHolderPortsV1=realHolderPortsV1,ignore:(pid:number)=>boolean=()=>false):CompilerLeftoverCensusV1{
 const resources=["native-fixed-image:"+directory,nativeStorageMappingResourceV1(nativeImageRootV1(directory))];
 const opened=ports.open(directory);
 const named=[["lease",ports.leases(leaseDirectory,resources).filter(row=>resources.includes(row.resource)).map(row=>row.pid)],["lane",ports.locks(directory)],["open",opened.kind==="held"?opened.holders.map(row=>row.pid):[]]] as const,sources=new Map<number,Set<"lease"|"lane"|"open">>();
 for(const [source,pids] of named)for(const pid of pids)(sources.get(pid)??sources.set(pid,new Set()).get(pid)!).add(source);
 const found:HostCommitmentHolderV1[]=[];
 for(const [pid,own] of [...sources].sort((left,right)=>left[0]-right[0])){
  const live=ignore(pid)?undefined:ports.process(pid);if(live!==undefined)found.push(Object.freeze({pid,command:live.command,ageSeconds:live.ageSeconds,sources:Object.freeze([...own])}));
 }
 if(found.length>0)return Object.freeze({kind:"held" as const,holders:Object.freeze(found)});
 return opened.kind==="unknown"?opened:Object.freeze({kind:"free" as const});
}

const commandOfProcessV1=(pid:number):string|undefined=>{
 if(process.platform==="win32"){const table=systemWindowsMemoryPortV1().processes(),row=table.known?table.rows.find(candidate=>candidate.pid===pid):undefined;return row?.commandLine??row?.name;}
 const result=spawnSync("ps",["-ww","-p",String(pid),"-o","command="],{encoding:"utf8",timeout:OPEN_FILE_SCAN_MILLISECONDS});
 return result.error?undefined:result.stdout.trim()||undefined;
};

/** 🔌️ The real observations. */
export const realHolderPortsV1:CompilerHolderPortsV1=Object.freeze({
 leases:(leaseDirectory,resources)=>resources.flatMap(resource=>{try{const holder=leaseHolderOfV1(leaseDirectory,resource,"exclusive");return holder===undefined?[]:[{resource,pid:holder.pid}];}catch{return [];}}),
 locks:directory=>{
  const locks=join(directory,"m","u","k"),pids:number[]=[];
  try{
   for(const name of readdirSync(locks).filter(entry=>entry.endsWith(".lock"))){
    try{const {pid,startMs}=JSON.parse(readFileSync(join(locks,name),"utf8")) as {pid?:unknown;startMs?:unknown};if(typeof pid==="number"&&compilerStoreLockOwnerV1(pid,typeof startMs==="number"?startMs:undefined))pids.push(pid);}catch{}
   }
  }catch{}
  return pids;
 },
 open:directory=>lstatSync(directory,{throwIfNoEntry:false})===undefined?{kind:"free"}:askHoldersSyncV1(compilerOpenFileQuestionV1(directory,compilerImageMountedV1(directory))),
 process:pid=>{
  if(!compilerStoreProcessAliveV1(pid))return undefined;
  const started=readProcessStartV1(pid);
  if(started==="gone")return undefined;
  return {command:commandOfProcessV1(pid)??"unknown",ageSeconds:typeof started==="number"?Math.max(0,Math.floor((Date.now()-started)/1000)):0};
 }
});
