import {existsSync,lstatSync,readdirSync,realpathSync,rmSync} from "node:fs";
import {join,sep} from "node:path";
import budget from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json" with {type:"json"};
import {cacheRootIdsV1,cacheLedgerV1,cacheRootDirectoryV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {undeclaredEntriesV1} from "../../../🧹️cache-gc/🏃️runner/🟦️.ts";
import {readRemoteCachePolicyV1,requireRemoteCacheShapeV1} from "../../../🌐️remote-cache/🟦️.ts";
import {readSidecarCodeRecordV1} from "../../../🌐️remote-execution/🛰️sidecar/📇️code-record/🟦️.ts";
import {sidecarRestartPolicyV1} from "../../../🌐️remote-execution/🛰️sidecar/🟦️.ts";
import type {DoctorPolicyV1,RemoteRetentionFactsV1,SidecarCodeStaleFactsV1} from "../../🟦️.ts";
import {readJsonFileV1,type DoctorPortsV1} from "../../🔌️ports/🟦️.ts";
import type {DoctorProbeV1,DoctorRepairRunV1} from "../📋️contract/🟦️.ts";

type Declaration=DoctorPolicyV1["caches"]["deadPublications"][number];
type Candidate=Readonly<{path:string;pid:number;partition:string}>;

const realOf=(path:string):string|undefined=>{try{return realpathSync(path);}catch{return undefined;}};
const directories=(path:string):string[]=>{try{return readdirSync(path,{withFileTypes:true}).filter(entry=>entry.isDirectory()).map(entry=>join(path,entry.name));}catch{return [];}};

/** 🔭️ Expands a declared publication folder pattern (`*` stands for every subfolder) below one partition. */
function folders(base:string,pattern:readonly string[]):readonly string[]{
 let current=[base];
 for(const segment of pattern)current=segment==="*"?current.flatMap(directories):current.map(path=>join(path,segment));
 return current.filter(path=>existsSync(path));
}

/** 🧟️ Finds the per-process publications of processes that do not exist and that were quiet for the declared time; a process that cannot be signalled counts as alive. */
export function deadPublicationsV1(ports:DoctorPortsV1,policy:DoctorPolicyV1["caches"]):readonly Candidate[]{
 const found:Candidate[]=[];
 for(const declaration of policy.deadPublications as readonly Declaration[]){
  const partition=(budget.partitions as Record<string,{directory:string}>)[declaration.partition];if(!partition)continue;
  const expression=new RegExp("^"+declaration.prefix+"(\\d+)$","u"),base=join(ports.root,...partition.directory.split("/")),boundary=realOf(base);
  if(boundary===undefined)continue;
  for(const folder of folders(base,declaration.path)){
   const real=realOf(folder);if(real===undefined||real!==boundary&&!real.startsWith(boundary+sep))continue;
   let names:import("node:fs").Dirent[];try{names=readdirSync(folder,{withFileTypes:true});}catch{continue;}
   for(const entry of names){
    const match=expression.exec(entry.name);if(!match||!entry.isDirectory())continue;
    const pid=Number(match[1]),path=join(folder,entry.name);
    let info;try{info=lstatSync(path);}catch{continue;}
    if(info.isSymbolicLink()||ports.alive(pid)||ports.now()-info.mtimeMs<policy.deadPublicationQuietSeconds*1000)continue;
    found.push({path,pid,partition:declaration.partition});
   }
  }
 }
 return found;
}

/** 📏️ Sums the allocated bytes of a tree without following links, up to a bounded number of entries. */
export function allocatedBytesV1(path:string,limit:number):Readonly<{bytes:number;partial:boolean;entries:number}>{
 let bytes=0,seen=0;const stack=[path];
 while(stack.length){
  const directory=stack.pop()!;let entries:import("node:fs").Dirent[];
  try{entries=readdirSync(directory,{withFileTypes:true});}catch{continue;}
  for(const entry of entries){
   if(++seen>limit)return {bytes,partial:true,entries:seen-1};
   const child=join(directory,entry.name);
   if(entry.isDirectory()){stack.push(child);continue;}
   try{const info=lstatSync(child);bytes+=info.blocks?info.blocks*512:info.size;}catch{}
  }
 }
 return {bytes,partial:false,entries:seen};
}

/** 🌐️ The retained share of the puts of the last 24 h that the remote cache server of this machine recorded after its last collection (`.retention/status.json`), judged against the thresholds of the remote cache policy; nothing when no server left a record, the record is damaged, older than its window or has no puts. */
export async function remoteRetentionFactsV1(ports:DoctorPortsV1):Promise<RemoteRetentionFactsV1|undefined>{
 const policy=readRemoteCachePolicyV1().server.retention,{remoteCacheDirectoryV1}=await import("../../../🌐️remote-cache/⌨️command/🟦️.ts");
 const value=readJsonFileV1(join(await remoteCacheDirectoryV1(ports.root),".retention","status.json"),65536);
 if(value===undefined)return undefined;
 try{requireRemoteCacheShapeV1("RetentionRecord",value,"Closed remote cache retention record required");}catch{return undefined;}
 const record=value as Readonly<{atMs:number;retained:Readonly<{puts:number;presentShare:number|null;windowSeconds:number;fundedBelowMinimum:boolean;fundedHours:number|null;minimumAgeSeconds:number}>}>;
 if(record.retained.presentShare===null||ports.now()-record.atMs>record.retained.windowSeconds*1000)return undefined;
 return {puts:record.retained.puts,retainedPercent:Math.round(record.retained.presentShare*1000)/10,warnBelowPercent:policy.warnBelowPercent,warnMinimumPuts:policy.warnMinimumPuts,...record.retained.fundedBelowMinimum&&record.retained.fundedHours!==null?{fundedBelowMinimum:true as const,fundedHours:record.retained.fundedHours,minimumHours:Math.round(record.retained.minimumAgeSeconds/3600)}:{}};
}

/** 🕰️ The build sidecar roles of this machine that run older code than the tree has for longer than the reload bound of the restart schema: every role writes `code-<role>.json` (its running closure against the closure on disk) at least once a minute; a record that stopped being written (its process is gone) says nothing. */
export function sidecarCodeFactsV1(ports:DoctorPortsV1):readonly SidecarCodeStaleFactsV1[]{
 const bound=sidecarRestartPolicyV1.reloadWithinMilliseconds,now=ports.now(),rows:SidecarCodeStaleFactsV1[]=[];
 let names:string[]=[];try{names=readdirSync(join(ports.root,".cache","f","sidecars"));}catch{}
 for(const name of names.sort()){
  const role=/^code-([a-z]+)\.json$/u.exec(name)?.[1];if(role===undefined)continue;
  const row=readSidecarCodeRecordV1(ports.root,role);
  if(row===undefined||row.current||row.staleSinceMs===null||now-row.atMs>=120_000||now-row.staleSinceMs<=bound)continue;
  rows.push({role,staleMinutes:Math.floor((now-row.staleSinceMs)/60000)});
 }
 return rows;
}

/** 🧹️ Removes the dead publications; each target is re-derived and re-checked right before it goes, links are never followed and nothing outside its partition is touched. */
async function repair(ports:DoctorPortsV1,context:Parameters<DoctorProbeV1["read"]>[1],dryRun:boolean):Promise<DoctorRepairRunV1>{
 let removed=0,bytes=0,budgetLeft=context.policy.caches.walkEntries;
 for(const target of deadPublicationsV1(ports,context.policy.caches)){
  ports.signal.throwIfAborted();
  const partition=(budget.partitions as Record<string,{directory:string}>)[target.partition]!,boundary=realpathSync(join(ports.root,...partition.directory.split("/")));
  let real:string;try{real=realpathSync(target.path);}catch{continue;}
  if(!real.startsWith(boundary+sep)||ports.alive(target.pid)||lstatSync(target.path).isSymbolicLink())continue;
  const size=allocatedBytesV1(target.path,Math.max(1,budgetLeft));bytes+=size.bytes;budgetLeft-=size.entries;removed++;
  if(!dryRun)rmSync(target.path,{recursive:true,force:true});
 }
 return removed===0?{removed:0,bytes:0,status:"nothing"}:{removed,bytes};
}

/** ⚡️ The cache facts that need no tree walk: dead per-process publications with their size, retired roots that still exist, entries nobody declared and the retained share of the remote cache. */
export const cachesProbeV1:DoctorProbeV1=Object.freeze({
 area:"caches",phase:1,
 repairs:[Object.freeze({id:"caches-dead-publications",area:"caches" as const,run:repair})],
 async read(ports,context){
  const dead=deadPublicationsV1(ports,context.policy.caches);let bytes=0,partial=false,budgetLeft=context.policy.caches.walkEntries;
  for(const target of dead){
   ports.signal.throwIfAborted();
   const size=allocatedBytesV1(target.path,Math.max(1,budgetLeft));bytes+=size.bytes;partial=partial||size.partial;budgetLeft-=size.entries;
  }
  const ledger=cacheLedgerV1(),retired:string[]=[],undeclared:string[]=[];
  for(const row of ledger.retirements)if(existsSync(join(cacheRootDirectoryV1(ports.root,ledger,row.root),...row.directory.split("/"))))retired.push(row.root+":"+row.directory);
  for(const root of cacheRootIdsV1(ledger)){
   ports.signal.throwIfAborted();
   for(const name of await undeclaredEntriesV1(ports.root,ledger,root))undeclared.push(root+":"+name);
  }
  const remoteRetention=await remoteRetentionFactsV1(ports),sidecarCode=sidecarCodeFactsV1(ports);
  return {sections:{caches:{deadPublications:dead.length,deadPublicationBytes:bytes,deadPublicationPartial:partial,retired,undeclared,...remoteRetention===undefined?{}:{remoteRetention},...sidecarCode.length===0?{}:{sidecarCode}}}};
 },
});
