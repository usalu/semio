import type {Stats} from "node:fs";
import {lstat,readdir,realpath,rm,stat} from "node:fs/promises";
import {basename,join,sep} from "node:path";
import type {RunBoundV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📜️run-record/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {lstatEachV1} from "../../../⚡️concurrent-stat/🟦️.ts";
import {CACHE_RUNTIME_V1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {workAtV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🛟️work/🟦️.ts";

/** 📐️ The bounds of the writers that had none: waves, footprint logs, read verdicts and temporary directories (single source: the schema document of the recovery, definition `Bounds`). */
export type DiskBoundsV1=Readonly<{version:1;waves:Readonly<{maximumAgeMilliseconds:number;keepNewest:number}>;footprintLogs:Readonly<{maximumAgeMilliseconds:number;keepNewest:number}>;readVerdicts:Readonly<{maximumAgeMilliseconds:number;directoryPattern:string}>;temporaryDirectories:Readonly<{minimumAgeMilliseconds:number;maximumAgeMilliseconds:number;prefix:string}>;obsoleteCodeSnapshots:Readonly<{maximumAgeMilliseconds:number;keepNewest:number}>;laneCodegenLeftovers:Readonly<{maximumAgeMilliseconds:number;namePattern:string;buildDirectory:string;outputDirectory:string;maximumDepthToBuild:number;maximumDepth:number}>;testScratch:Readonly<{maximumAgeMilliseconds:number;keepNewest:number}>;typecheckState:Readonly<{maximumAgeMilliseconds:number;keepNewest:number}>;runRecords:RunBoundV1;landOverlays:Readonly<{maximumAgeMilliseconds:number;keepNewest:number}>;compiledCache:Readonly<{maximumBytes:number;maximumAgeMilliseconds:number;minimumIdleMilliseconds:number;scratchGraceMilliseconds:number}>}>;
export const DISK_BOUNDS_V1:DiskBoundsV1=Object.freeze(JSON.parse(JSON.stringify(schema.definitions.Bounds.const)));

/** 📄️ One entry of a directory a bound judges: its name, the newest write below it and the bytes it holds. */
export type BoundEntryV1=Readonly<{name:string;newestMs:number;bytes:number}>;
type BoundDirectoryEntryV1=BoundEntryV1&Readonly<{directory:boolean}>;

/** ⏳️ Selects the entries that are expired: older than the maximum age and not among the newest `keepNewest` (waves, test scratch). Pure. */
export function selectExpiredV1(entries:readonly BoundEntryV1[],now:number,bound:Readonly<{maximumAgeMilliseconds:number;keepNewest:number}>):readonly string[]{
 const newest=[...entries].sort((first,second)=>second.newestMs-first.newestMs||(first.name<second.name?-1:1));
 return newest.filter((entry,index)=>index>=bound.keepNewest&&now-entry.newestMs>bound.maximumAgeMilliseconds).map(entry=>entry.name);
}

/** 🔁️ Selects the entries a rotation drops: older than the maximum age or beyond the newest `keepNewest`, so the count is bounded whatever the age (footprint logs). Pure. */
export function selectRotatedV1(entries:readonly BoundEntryV1[],now:number,bound:Readonly<{maximumAgeMilliseconds:number;keepNewest:number}>):readonly string[]{
 const newest=[...entries].sort((first,second)=>second.newestMs-first.newestMs||(first.name<second.name?-1:1));
 return newest.filter((entry,index)=>index>=bound.keepNewest||now-entry.newestMs>bound.maximumAgeMilliseconds).map(entry=>entry.name);
}

/** 🧬️ Selects finished verdict directories by the authored reader name, age and live process custody. */
export function finishedReadVerdictV1(now:number,bound:DiskBoundsV1["readVerdicts"],alive:(pid:number)=>boolean):(entry:BoundDirectoryEntryV1)=>boolean{
 const pattern=new RegExp(bound.directoryPattern,"u");
 return entry=>{
  if(!entry.directory||now-entry.newestMs<=bound.maximumAgeMilliseconds)return false;
  const pid=pattern.exec(entry.name)?.[1];
  return pid!==undefined&&!alive(Number(pid));
 };
}

/** 🗑️ Selects the temporary directories of the build system to remove: a name that carries the pid of its creator (`semio-<tag>-<pid>-<random>`) goes once that process is gone and the directory is older than the minimum age, every other one once it is older than the maximum age; sockets, files, names without the prefix and names without the random suffix of a made temporary directory (the runtime root `semio-repo`, `semio-footprint`, `semio-scratch`) never go. Pure. */
export function selectTemporaryV1(entries:readonly (BoundEntryV1&Readonly<{directory:boolean}>)[],now:number,bound:DiskBoundsV1["temporaryDirectories"],alive:(pid:number)=>boolean):readonly string[]{
 return entries.filter(entry=>{
  if(!entry.directory||!entry.name.startsWith(bound.prefix)||!/-[A-Za-z0-9]{6}$/u.test(entry.name))return false;
  const age=now-entry.newestMs,named=/-([1-9]\d{0,9})-[A-Za-z0-9]{6}$/u.exec(entry.name)?.[1];
  if(named!==undefined&&Number(named)<=0x7fffffff)return age>bound.minimumAgeMilliseconds&&!alive(Number(named));
  return age>bound.maximumAgeMilliseconds;
 }).map(entry=>entry.name);
}

/** 📏️ The allocated bytes below a path, counted with a bounded number of entries (`limit`); symbolic links are counted, not followed. The entries of a directory are read a few at a time, and with `recentMs` the walk ends as soon as a write younger than that is found (`complete` is then false and `newestMs` is the newest write seen, which already proves the entry recent), so judging an entry by its age never walks a tree that is plainly in use. */
export async function boundedBytesV1(path:string,limit:number,signal?:AbortSignal,recentMs?:number):Promise<Readonly<{bytes:number;newestMs:number;complete:boolean}>>{
 let bytes=0,newestMs=0,seen=0;
 const first=await lstat(path).catch(()=>undefined);
 if(first===undefined)return{bytes,newestMs,complete:true};
 const visit=(info:Stats):boolean=>{bytes+=info.blocks*512;newestMs=Math.max(newestMs,info.mtimeMs);return recentMs!==undefined&&Date.now()-newestMs<recentMs;};
 if(visit(first)||++seen>=limit)return{bytes,newestMs,complete:false};
 const stack=first.isDirectory()?[path]:[];
 while(stack.length){
  signal?.throwIfAborted();
  const current=stack.pop()!,names=await readdir(current).catch(()=>[] as string[]);
  signal?.throwIfAborted();
  for(let from=0;from<names.length;from+=CACHE_RUNTIME_V1.checkEvery){
   const batch=names.slice(from,from+CACHE_RUNTIME_V1.checkEvery),paths=batch.map(name=>join(current,name)),answers=await lstatEachV1(paths,CACHE_RUNTIME_V1.statConcurrency);
   signal?.throwIfAborted();
   for(const [index,answer] of answers.entries()){
    if(answer instanceof Error)continue;
    if(visit(answer)||++seen>=limit)return{bytes,newestMs,complete:false};
    if(answer.isDirectory())stack.push(paths[index]!);
   }
  }
 }
 return{bytes,newestMs,complete:true};
}

/** 👀️ Reads the entries of a directory with the newest write below each and its bytes, never following links. */
export async function boundEntriesV1(directory:string,limit:number,signal?:AbortSignal,candidate?:(entry:BoundDirectoryEntryV1)=>boolean,recentMs?:number,read:(path:string)=>Promise<Readonly<{bytes:number;newestMs:number}>>=path=>boundedBytesV1(path,limit,signal,recentMs)):Promise<readonly BoundDirectoryEntryV1[]>{
 const names=await readdir(directory).catch(()=>[] as string[]),rows:BoundDirectoryEntryV1[]=[];
 for(const name of names){
  signal?.throwIfAborted();
  const info=await lstat(join(directory,name)).catch(()=>undefined);
  if(info===undefined)continue;
  const entry={name,newestMs:info.mtimeMs,bytes:info.blocks*512,directory:info.isDirectory()&&!info.isSymbolicLink()};
  if(candidate!==undefined&&!candidate(entry))continue;
  const walked=await read(join(directory,name));
  rows.push({...entry,newestMs:Math.max(walked.newestMs,entry.newestMs),bytes:walked.bytes});
 }
 return rows;
}

/** 🗑️ Removes the named entries of a directory; an entry whose real path leaves the directory, a link, a name with a separator and a folder of somebody's work are refused, so a bound can only delete what is inside its own root. Answers the bytes removed. */
export async function removeBoundEntriesV1(directory:string,names:readonly string[],entries:readonly BoundEntryV1[],dryRun:boolean):Promise<number>{
 const root=await realpath(directory).catch(()=>undefined);
 if(root===undefined)return 0;
 let freed=0;
 for(const name of names){
  if(name===""||name.includes(sep)||name==="."||name==="..")continue;
  const path=join(directory,name),info=await lstat(path).catch(()=>undefined);
  if(info===undefined||info.isSymbolicLink()||workAtV1(path)!==undefined)continue;
  const real=await realpath(path).catch(()=>undefined);
  if(real===undefined||!real.startsWith(root+sep))continue;
  if(!dryRun)await rm(path,{recursive:true,force:true});
  freed+=entries.find(entry=>entry.name===name)?.bytes??0;
 }
 return freed;
}

/** 🧹️ Selects the files of one lane unit `out` directory that are codegen leftovers (name matches the declared pattern) and idle for the declared age. Pure. */
export function selectLaneCodegenLeftoversV1(entries:readonly (BoundEntryV1&Readonly<{directory:boolean}>)[],now:number,bound:DiskBoundsV1["laneCodegenLeftovers"]):readonly string[]{
 const pattern=new RegExp(bound.namePattern,"u");return entries.filter(entry=>!entry.directory&&pattern.test(entry.name)&&now-entry.newestMs>=bound.maximumAgeMilliseconds).map(entry=>entry.name);
}

/** 🧹️ Removes the codegen leftovers of every `out` directory below `lanes` (`<lane>/…/build/<package>/<hash>/out`, the `build` directory at most `maximumDepthToBuild` directories below a lane, nothing deeper than `maximumDepth`); answers the bytes freed. */
export async function sweepLaneCodegenLeftoversV1(input:Readonly<{directory:string;limit:number;dryRun:boolean;signal?:AbortSignal;now:number;bound:DiskBoundsV1["laneCodegenLeftovers"]}>):Promise<number>{
 let freed=0;
 const walk=async(directory:string,depth:number,inBuild:boolean):Promise<void>=>{
  input.signal?.throwIfAborted();
  if(inBuild&&basename(directory)===input.bound.outputDirectory){freed+=(await applyBoundV1({directory,limit:input.limit,dryRun:input.dryRun,signal:input.signal,select:entries=>selectLaneCodegenLeftoversV1(entries,input.now,input.bound)})).freedBytes;return;}
  if(depth>=input.bound.maximumDepth)return;
  for(const entry of await readdir(directory,{withFileTypes:true}).catch(()=>[]))if(entry.isDirectory()&&!entry.isSymbolicLink()&&(inBuild||(entry.name===input.bound.buildDirectory?depth<=input.bound.maximumDepthToBuild:depth<input.bound.maximumDepthToBuild)))await walk(join(directory,entry.name),depth+1,inBuild||entry.name===input.bound.buildDirectory);
 };
 for(const lane of await readdir(input.directory,{withFileTypes:true}).catch(()=>[]))if(lane.isDirectory()&&!lane.isSymbolicLink())await walk(join(input.directory,lane.name),0,false);
 return freed;
}

/** 🧺️ One bound applied to a real directory: reads its entries (`read` replaces the bounded walk), selects by the rule, drops what `refuse` keeps and removes the rest inside the directory only. */
export async function applyBoundV1(input:Readonly<{directory:string;limit:number;dryRun:boolean;signal?:AbortSignal;candidate?:(entry:BoundDirectoryEntryV1)=>boolean;recentMs?:number;read?:(path:string)=>Promise<Readonly<{bytes:number;newestMs:number}>>;select(entries:readonly BoundDirectoryEntryV1[]):readonly string[];refuse?:(path:string)=>Promise<boolean>}>):Promise<Readonly<{removed:readonly string[];freedBytes:number}>>{
 const entries=await boundEntriesV1(input.directory,input.limit,input.signal,input.candidate,input.recentMs,input.read),names:string[]=[];
 for(const name of input.select(entries))if(!await input.refuse?.(join(input.directory,name)))names.push(name);
 return{removed:names,freedBytes:await removeBoundEntriesV1(input.directory,names,entries,input.dryRun)};
}

/** 🧪️ Whether a path exists as a directory, for the callers that skip an absent root. */
export const boundRootPresentV1=async(path:string):Promise<boolean>=>(await stat(path).catch(()=>undefined))?.isDirectory()===true;
