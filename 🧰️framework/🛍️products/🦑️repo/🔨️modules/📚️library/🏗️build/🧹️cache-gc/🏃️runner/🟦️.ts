import {gitQuietEnvironmentV1} from "../../../../../../../🔨️modules/🏃️process/🧰️tools/🌿️git/🔕️monitor/🟦️.ts";
import {spawn,spawnSync} from "node:child_process";
import {processPidExistsV1} from "../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts"
import {chmod,lstat,mkdir,readdir,readFile,realpath,rename,rmdir,stat,unlink,utimes,writeFile} from "node:fs/promises";
import {lstatSync,realpathSync,type Dirent} from "node:fs";
import {nativeDirectoryProtocolV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {nativeStatfsV1,nativeStorageBackendOfDirectoryV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {INODE_PRESSURE_V1,inodePressureBoundaryV1,inodePressureFactsV1,inodePressurePlansV1,removeInodePressureUnitV1,type InodeBoundaryV1,type InodePressureV1} from "../🔢️inode-pressure/🟦️.ts";
import {basename,dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {CACHE_GC_LIMITS_V1} from "../🧬️schema/🟦️.ts";
import {lstatEachV1} from "../../⚡️concurrent-stat/🟦️.ts";
import {createNativeDirectorySharedReaderV1,type NativeDirectorySharedReaderV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🤲️shared-read/🟦️.ts";
import ticket from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🧬️schema/📜️ticket/🔣️json/🟦️.ts";
import budgetPolicy from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json" with {type:"json"};
import {CACHE_ROOT_IDS_V1,cacheRootIdsV1,CACHE_RUNTIME_V1,CACHE_SIZE_FILE_V1,cacheAreaBudgetBytesV1,cacheAreaDirectoryV1,cacheAreaImageDirectoryV1,cacheFundedImageDirectoriesV1,cacheRootDirectoryV1,cacheStrayNamesV1,cacheTextV1,classifyCachePathV1,formatCacheBytesV1,cacheRecencyMsV1,formatCacheReasonV1,planCacheCollectionV1,readCacheSizeLedgerV1,type CacheAreaRowV1,type CacheEntryRowV1,type CacheLanguageV1,type CacheLedgerV1,type CachePartitionBudgetsV1,type CachePartitionRowV1,type CacheRemovalV1,type CacheReportV1,type CacheRootIdV1,type CacheSizeLedgerV1,type CacheSizeRecordV1,type CacheSourceV1,type CacheTargetPlanV1,type CacheTargetV1,type CacheUnitV1} from "../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {formatMachinePlanV1,planMachineBudgetV1,splitMachineBudgetV1,type MachinePlanV1,type MachinePolicyV1,type MachineSourceV1,type MachineUseV1} from "../../../⚡️caching/💾️storage/🧾️ledger/🎚️machine/🟦️.ts";
import { SqliteDatabaseV1 } from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗃️sqlite/🟦️.ts";
import {nativeFreeSpaceSyncV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";
import {requireNoWorkV1} from "../../../⚡️caching/💾️storage/🧾️ledger/🛟️work/🟦️.ts";
import {cacheDirectoryTaggedV1,removeEmptyUnknownFolderV1} from "../🪨️unknown/🟦️.ts";

const runtime=CACHE_RUNTIME_V1,protocol=ticket.definitions.Protocol.const,mount="m",tickets=new RegExp(protocol.ticketPattern,"u");

/** 🔌️ Everything the runner needs from its host: cancellation, a clock, progress, the exclusive non-blocking lease and the liveness probes; tests replace them. */
export type CacheRunnerPortsV1=Readonly<{
 signal:AbortSignal;
 now():number;
 progress(stage:string):Promise<void>;
 exclusive(resource:string):Promise<Readonly<{release():void}>|undefined>;
 alive(pid:number):boolean;
 sqliteFree(file:string):Promise<boolean>;
 atimeReliable?(directory:string):Promise<boolean>;
 strays?(workspace:string,ledger:CacheLedgerV1):Promise<readonly string[]>;
 mountPoints?():Promise<readonly string[]>;
 deviceOf?(path:string,device:number):number;
 platform?:NodeJS.Platform;
 images?:CacheImagesV1;
 delegate?(owner:string,areaId:string,dryRun:boolean,language:CacheLanguageV1,context?:Readonly<{machine:MachinePlanV1|null;selected:boolean;exactSelection?:boolean;reclaimBytes?:number;signal?:AbortSignal}>):Promise<string|undefined>;
 inodeFacts?(target:InodePressureV1):number|null;
 inodeBoundary?(target:InodePressureV1,base:string,unit:string):InodeBoundaryV1;
 charges?():readonly Readonly<{partition:string;receipt:number;policy:number}>[];
}>;

/** 👓️ What the collector asks of the image a path lives in: `run` executes one short step under the shared lease of that image (a path outside every image runs the step as it is). */
export type CacheImageReaderV1=Pick<NativeDirectorySharedReaderV1,"run">;
/** 🖼️ The shared readers of the cache images of a workspace, one per image, made on first use: `reader` answers the reader of the image a path lies in, `settle` gives every lease back and forgets the readers (before an owner takes an image exclusively, and at the end of a command). */
export type CacheImagesV1=Readonly<{reader(path:string):CacheImageReaderV1;settle():Promise<void>}>;
const direct:CacheImageReaderV1=Object.freeze({run:async<T>(body:()=>T|Promise<T>):Promise<T>=>body()});

/** 🔎️ The reader of the image a path lies in; without readers, or for a path outside every image, the step runs as it is. */
export function cacheImageReaderOfV1(images:CacheImagesV1|undefined,path:string):CacheImageReaderV1{return images?.reader(path)??direct;}

/** 🏭️ Makes the readers of the images of the declared partitions and of the funded images (`funded`, the compiler lanes of the areas that live in one, see `cacheFundedImageDirectoriesV1`): a step holds the shared lease of its image only while it runs, a hold ends after the idle release or the hold limit of the reader, and a wait behind a waiting exclusive writer ends after `timeoutMs`. The partition that holds the lease directory has no reader (a lease cannot guard its own directory). */
export function createCacheImagesV1(input:Readonly<{workspace:string;partitions:CachePartitionBudgetsV1;funded?:readonly string[];leaseDirectory:string;signal:AbortSignal;timeoutMs:number}>):CacheImagesV1{
 const leases=resolve(input.leaseDirectory),directories=[...Object.values(input.partitions).map(partition=>join(input.workspace,partition.directory)),...input.funded??[]].filter(directory=>!insideBase(resolve(directory),leases)),readers=new Map<string,NativeDirectorySharedReaderV1>();
 return Object.freeze({
  reader(path:string):CacheImageReaderV1{
   const target=resolve(path),image=directories.find(directory=>target===resolve(directory)||insideBase(resolve(directory),target));
   if(image===undefined)return direct;
   let reader=readers.get(image);
   if(reader===undefined){reader=createNativeDirectorySharedReaderV1({leaseDirectory:input.leaseDirectory,imageDirectory:image,signal:input.signal,timeoutMs:input.timeoutMs});readers.set(image,reader);}
   return reader;
  },
  async settle():Promise<void>{const open=[...readers.values()];readers.clear();for(const reader of open)await reader.close();}
 });
}

/** 🚫️ Whether an error is a lease wait that ended: another process holds or awaits the image exclusively. */
export function cacheLeaseRefusedV1(error:unknown):boolean{return /timed out/iu.test(String((error as Error)?.message??error));}

/** 🧟️ Asks the operating system whether a process still exists; a process we may not signal still exists. */
export function cachePidAliveV1(pid:number):boolean{
 return processPidExistsV1(pid);
}

/** 🥀️ Asks git for the ignored directories of the checkout and keeps those that carry a cache root name below a member directory (never the root itself, never inside an ignored segment or an excluded directory, never a link); git absent, too slow or cancelled means none were found. */
export async function cacheStrayRootsV1(workspace:string,ledger:CacheLedgerV1,signal:AbortSignal):Promise<readonly string[]>{
 const rule=ledger.strays;if(rule===undefined||signal.aborted)return[];
 const names=new Set(cacheStrayNamesV1(ledger)),listing=await new Promise<string>(settle=>{
  const chunks:Buffer[]=[];let child:ReturnType<typeof spawn>|undefined;
  const finish=(text:string):void=>{clearTimeout(timer);signal.removeEventListener("abort",stop);settle(text);},stop=():void=>{child?.kill();finish("");},timer=setTimeout(stop,CACHE_GC_LIMITS_V1.strayScanMilliseconds);
  signal.addEventListener("abort",stop,{once:true});
  try{child=spawn("git",["-c","core.quotepath=off","ls-files","-z","--others","--ignored","--exclude-standard","--directory"],{cwd:workspace,env:gitQuietEnvironmentV1(process.env),stdio:["ignore","pipe","ignore"],windowsHide:true});}catch{finish("");return;}
  child.stdout!.on("data",(chunk:Buffer)=>{chunks.push(chunk);});
  child.on("error",()=>finish(""));child.on("close",code=>finish(code===0?Buffer.concat(chunks).toString("utf8"):""));
 });
 return Object.freeze(listing.split("\0").filter(entry=>entry.endsWith("/")).map(entry=>entry.slice(0,-1)).filter(entry=>{
  const parts=entry.split("/");
  return parts.length>1&&names.has(parts.at(-1)!)&&!parts.some(part=>rule.ignoredSegments.includes(part))&&!rule.excludedDirectories.includes(parts[0]!);
 }).sort());
}

/** ⛰️ Lists every mount point of the machine, so no directory that has a volume mounted below it is ever emptied; Windows has no mount table and lists none. A table that cannot be read is a failure, never an empty list. */
export async function cacheMountPointsV1(platform:NodeJS.Platform=process.platform):Promise<readonly string[]>{
 if(platform==="win32")return[];
 if(platform==="linux")return Object.freeze((await readFile("/proc/self/mounts","utf8")).split("\n").map(line=>line.split(" ")[1]?.replace(/\\([0-7]{3})/gu,(_,code:string)=>String.fromCharCode(parseInt(code,8)))).filter((point):point is string=>!!point));
 const table=spawnSync(platform==="darwin"?"/sbin/mount":"mount",{encoding:"utf8",timeout:10000});
 if(table.status!==0||!table.stdout)throw Error("mount table unreadable");
 return Object.freeze(table.stdout.split("\n").map(line=>/^.+? on (.+) \([^()]*\)$/u.exec(line)?.[1]).filter((point):point is string=>!!point));
}

const creatorClaim=/^\.native-birth-[a-f0-9]{32}\.jsonl$/u;

/** 🐣️ Names the creator claim that keeps a unit: the unit is one, or a claim beside it names the unit or something below it; a claim beside it that cannot be read may name it, so it keeps it too.
 * @see ../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌱️birth/🧾️claim/🧬️schema/🔣️.json */
async function creatorClaimHolderV1(unit:string,real:string):Promise<string|undefined>{
 if(creatorClaim.test(basename(unit)))return "native-creator-claim";
 const parent=dirname(unit);let names:string[];try{names=await readdir(parent);}catch(error){return (error as NodeJS.ErrnoException).code==="ENOENT"?undefined:"native-claims-unreadable";}
 for(const name of names){
  if(!creatorClaim.test(name))continue;
  let directory:unknown;try{directory=(JSON.parse((await readFile(join(parent,name),"utf8")).split("\n")[0]!) as {request?:{directory?:unknown}}).request?.directory;}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")continue;return "native-claims-unreadable";}
  if(typeof directory!=="string")return "native-claims-unreadable";
  if([unit,real].some(path=>directory===path||directory.startsWith(path+sep)))return "native-creator-claim";
 }
 return undefined;
}

/** 🔐️ Proves a SQLite lease file is unheld: an exclusive transaction without waiting only succeeds when no process holds a shared or exclusive lock; the probe gives the file its times back, so asking never counts as using it. */
export async function cacheSqliteFreeV1(file:string):Promise<boolean>{
 const {Database}={ Database: SqliteDatabaseV1 };let database:InstanceType<typeof Database>|undefined;
 const before=await lstat(file).catch(()=>undefined);
 try{database=new Database(file,{create:false,readwrite:true});database.exec("PRAGMA busy_timeout=0");database.exec("BEGIN EXCLUSIVE");database.exec("ROLLBACK");return true;}
 catch(error){return !/locked|busy/iu.test(String((error as Error).message));}
 finally{try{database?.close();}catch{}if(before)await utimes(file,before.atime,before.mtime).catch(()=>undefined);}
}

/** 🕰️ Proves that reading a file moves its access time on the volume of a directory: a probe file is dated two days back and read once. A volume mounted without access times (`noatime`, the default of Windows) never does, so the recency of a cache that is only read there says nothing about whether somebody uses it. */
export async function cacheAtimeReliableV1(directory:string):Promise<boolean>{
 const path=join(directory,`.atime-probe-${process.pid}-${Date.now()}`),past=new Date(Date.now()-CACHE_GC_LIMITS_V1.atimeProbeAgeMilliseconds);
 try{await writeFile(path,"x");await utimes(path,past,past);await readFile(path);return (await stat(path)).atimeMs>past.getTime()+CACHE_GC_LIMITS_V1.atimeProbeToleranceMilliseconds;}
 catch{return false;}
 finally{await unlink(path).catch(()=>undefined);}
}

/** 🏭️ Completes the host ports with the portable defaults. */
export function cacheRunnerPortsV1(ports:Pick<CacheRunnerPortsV1,"signal"|"progress"|"exclusive">&Partial<CacheRunnerPortsV1>):CacheRunnerPortsV1{
 return Object.freeze({now:()=>Date.now(),alive:cachePidAliveV1,sqliteFree:cacheSqliteFreeV1,atimeReliable:cacheAtimeReliableV1,...ports});
}

type Ticker=()=>Promise<void>;
function ticker(ports:CacheRunnerPortsV1,stage:()=>string):Ticker{
 let last=-Infinity;
 return async()=>{ports.signal.throwIfAborted();const now=ports.now();if(now-last>=runtime.progressIntervalMs){last=now;await ports.progress(stage());ports.signal.throwIfAborted();}};
}

/** 📏️ What one bounded walk found: allocated bytes, newest file time, entries visited, and the lease files and queues inside. */
export type CacheMeasureV1=Readonly<{present:boolean;bytes:number;recencyMs:number;entries:number;partial:boolean;sqlite:readonly string[];queues:readonly string[];claimed?:boolean}>;

/** 🚶️ Walks one tree without following links, counts hardlinks once, takes recency from file times only (directory times only when no file exists), and stops at the entry limit or on cancellation. Every touch of the tree is one short step under the shared lease of its image: one directory listing, or one batch of `checkEvery` entries; no descriptor outlives a step. */
export async function measureCacheTreeV1(path:string,ports:CacheRunnerPortsV1,limit:number,stage:string="",recentMs?:number):Promise<CacheMeasureV1>{
 const reader=cacheImageReaderOfV1(ports.images,path);
 let first;try{first=await reader.run(()=>lstat(path));}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return{present:false,bytes:0,recencyMs:0,entries:0,partial:false,sqlite:[],queues:[]};throw error;}
 const allocated=(info:{size:number;blocks?:number}):number=>info.blocks?info.blocks*512:info.size,seen=new Set<string>(),sqlite:string[]=[],queues:string[]=[];
 let bytes=0,files=0,entries=0,partial=false,claimed=false;const tick=ticker(ports,()=>stage+"-"+entries+"-entries-"+Math.round(bytes/1048576)+"-MiB");
 if(!first.isDirectory())return{present:true,bytes:first.isSymbolicLink()?0:allocated(first),recencyMs:cacheRecencyMsV1(first,ports.now()),entries:1,partial:false,sqlite:path.endsWith(".sqlite")?[path]:[],queues:[]};
 const stack=[path];let recency=0,directories=first.mtimeMs;
 while(stack.length){
  await tick();
  const listings=await Promise.all(stack.splice(-runtime.directoryConcurrency).map(async directory=>{
   try{return{directory,children:await reader.run(()=>readdir(directory,{withFileTypes:true}))};}
   catch(error){const code=(error as NodeJS.ErrnoException).code;if(code==="ENOENT"||code==="ENOTDIR")return{directory,children:[]};if(code==="EACCES"||code==="EPERM"){partial=true;return{directory,children:[]};}throw error;}
  }));
  const items=listings.flatMap(({directory,children})=>{if(directory.endsWith(".queue")&&queues.length<runtime.sqliteProbesPerUnit)queues.push(directory);return children.map(child=>({directory,child}));});
  for(let from=0;from<items.length;from+=runtime.checkEvery){
   await tick();
   const stop=await reader.run(async():Promise<boolean>=>{
    const batch=items.slice(from,from+runtime.checkEvery),stats=await lstatEachV1(batch.map(({directory,child})=>join(directory,child.name)),runtime.statConcurrency);
    for(const [index,{directory,child}] of batch.entries()){
     if(++entries>limit){partial=true;return true;}
     const full=join(directory,child.name),result=stats[index]!;
     claimed||=creatorClaim.test(child.name);
     if(child.isDirectory()){stack.push(full);if(result instanceof Error){if((result as NodeJS.ErrnoException).code!=="ENOENT"){partial=true;directories=Math.max(directories,ports.now());recency=Math.max(recency,ports.now());}}else directories=Math.max(directories,result.mtimeMs);continue;}
     if(result instanceof Error){if((result as NodeJS.ErrnoException).code!=="ENOENT"){partial=true;recency=Math.max(recency,ports.now());}continue;}
     const info=result;
     if(info.isSymbolicLink())continue;
     if(info.nlink>1){const exact=Number.isSafeInteger(info.ino)?info:await lstat(full,{bigint:true}).catch(()=>info),key=exact.dev+":"+exact.ino;if(seen.has(key))continue;seen.add(key);}
     bytes+=allocated(info);files++;recency=Math.max(recency,cacheRecencyMsV1(info,ports.now()));
     if(child.name.endsWith(".sqlite")&&sqlite.length<runtime.sqliteProbesPerUnit)sqlite.push(full);
     if(recentMs!==undefined&&ports.now()-recency<recentMs){partial=true;return true;}
    }
    return false;
   });
   if(stop){stack.length=0;break;}
  }
 }
 return{present:true,bytes,recencyMs:files?recency:directories,entries,partial,sqlite,queues,claimed};
}

/** 🔒️ Names what holds a unit: a SQLite lease file with a live lock, or a queue ticket whose process is alive; nothing means nobody. */
export async function probeCacheHeldV1(measure:CacheMeasureV1,ports:CacheRunnerPortsV1):Promise<string|undefined>{
 for(const file of measure.sqlite){ports.signal.throwIfAborted();const reader=cacheImageReaderOfV1(ports.images,file);if(!await reader.run(()=>ports.sqliteFree(file)))return "sqlite:"+file;}
 for(const queue of measure.queues){
  ports.signal.throwIfAborted();const reader=cacheImageReaderOfV1(ports.images,queue);let names:string[];try{names=await reader.run(()=>readdir(queue));}catch(error){if(cacheLeaseRefusedV1(error))throw error;continue;}
  for(const name of names)if(tickets.test(name)){const pid=Number.parseInt(name.split("-")[1]!,protocol.pidBase);if(Number.isSafeInteger(pid)&&pid>0&&ports.alive(pid))return "pid:"+pid;}
 }
 return undefined;
}

const exists=(path:string,reader:CacheImageReaderV1):Promise<boolean>=>reader.run(()=>lstat(path).then(()=>true,()=>false));

async function partitionStateV1(directory:string,ports:CacheRunnerPortsV1,deep:boolean):Promise<Readonly<{state:CachePartitionRowV1["state"];usedBytes:number|null;capacityBytes:number|null;partial:boolean;walked:boolean}>>{
 const reader=cacheImageReaderOfV1(ports.images,directory);
 let outer;try{outer=await reader.run(()=>lstat(directory));}catch(error){if(cacheLeaseRefusedV1(error))throw error;return{state:"absent",usedBytes:null,capacityBytes:null,partial:false,walked:false};}
 const inner=join(directory,mount);let child;try{child=await reader.run(()=>lstat(inner));}catch(error){if(cacheLeaseRefusedV1(error))throw error;child=undefined;}
 const platform=ports.platform??process.platform,declaration=nativeStorageBackendOfDirectoryV1(directory,{platform}),mounted=declaration.capabilities.includes("mounted-volume")&&child?.isDirectory()===true&&child.dev!==outer.dev;
 if(mounted){const row=await nativeStatfsV1(inner,{platform,...(deep?{}:{maximumAgeMilliseconds:nativeDirectoryProtocolV1().usage.statusMaximumAgeMilliseconds})}),usedBytes=(row.blocks-row.bfree)*row.bsize,capacityBytes=row.blocks*row.bsize;return{state:"mounted",usedBytes:Number.isSafeInteger(usedBytes)&&usedBytes>=0&&usedBytes<=capacityBytes?usedBytes:null,capacityBytes,partial:false,walked:false};}
 if(await exists(join(directory,declaration.backingFilename),reader))return{state:"detached",usedBytes:null,capacityBytes:null,partial:false,walked:false};
 if(!child)return{state:"absent",usedBytes:null,capacityBytes:null,partial:false,walked:false};
 if(!deep)return{state:"directory",usedBytes:null,capacityBytes:null,partial:false,walked:false};
 const measure=await measureCacheTreeV1(inner,ports,runtime.statusEntriesPerTarget,"partition");
 return{state:measure.present?"directory":"absent",usedBytes:measure.present?measure.bytes:null,capacityBytes:null,partial:measure.partial,walked:true};
}

/** 🪪️ Reads the physical size an image was born with from its `image.json`; no such record (directory hosts, absent image) is null. */
export async function readImageEnvelopeV1(directory:string,images?:CacheImagesV1):Promise<number|null>{
 const reader=cacheImageReaderOfV1(images,directory);
 try{const value=JSON.parse(await reader.run(()=>readFile(join(directory,"image.json"),"utf8"))) as {maximumPhysicalBytes?:unknown};return Number.isSafeInteger(value.maximumPhysicalBytes)?value.maximumPhysicalBytes as number:null;}catch{return null;}
}

/** 📒️ Reads the size ledger of the repository cache root; a missing or damaged file is an empty ledger. */
export async function loadCacheSizesV1(workspace:string,ledger:CacheLedgerV1):Promise<CacheSizeLedgerV1>{
 try{return readCacheSizeLedgerV1(JSON.parse(await readFile(join(cacheRootDirectoryV1(workspace,ledger,"repository"),CACHE_SIZE_FILE_V1),"utf8")));}catch{return{version:1,records:{}};}
}

/** ✍️ Merges measured sizes into the size ledger (null forgets a key) and replaces the file atomically; losing a write only costs the next status a deep walk. */
export async function recordCacheSizesV1(workspace:string,ledger:CacheLedgerV1,updates:Readonly<Record<string,CacheSizeRecordV1|null>>):Promise<boolean>{
 if(!Object.keys(updates).length)return true;
 const directory=cacheRootDirectoryV1(workspace,ledger,"repository"),file=join(directory,CACHE_SIZE_FILE_V1),records:Record<string,CacheSizeRecordV1>={...(await loadCacheSizesV1(workspace,ledger)).records};
 for(const[key,value]of Object.entries(updates))if(value===null)delete records[key];else records[key]=value;
 const newest=Object.entries(records).sort((left,right)=>right[1].atMs-left[1].atMs||(left[0]<right[0]?-1:1)).slice(0,runtime.maximumSizeRecords);
 const temporary=file+"."+process.pid+".tmp";
 try{await mkdir(directory,{recursive:true});await writeFile(temporary,JSON.stringify({version:1,records:Object.fromEntries(newest.sort((left,right)=>left[0]<right[0]?-1:1))},null,1)+"\n");await rename(temporary,file);return true;}
 catch{await unlink(temporary).catch(()=>{});return false;}
}

type Sized=Readonly<{present:boolean;usedBytes:number|null;entries:number;partial:boolean;source:CacheSourceV1;recordedAtMs:number|null}>;
const MISSING:Sized={present:false,usedBytes:null,entries:0,partial:false,source:"unknown",recordedAtMs:null};
const UNMEASURED_FLEET:Sized={...MISSING,present:true,partial:true};

async function measureCollectionFleetV1(directory:string,id:string,record:CacheSizeRecordV1|undefined,ports:CacheRunnerPortsV1):Promise<Sized>{
 const reader=cacheImageReaderOfV1(ports.images,directory);
 let original;
 try{original=await reader.run(()=>lstat(directory,{bigint:true}));}catch(error){ports.signal.throwIfAborted();return(error as NodeJS.ErrnoException).code==="ENOENT"?MISSING:UNMEASURED_FLEET;}
 if(!original.isDirectory())return UNMEASURED_FLEET;
 if(record&&!record.partial)return{present:true,usedBytes:record.usedBytes,entries:0,partial:false,source:"recorded",recordedAtMs:record.atMs};
 try{
  const measure=await measureCacheTreeV1(directory,ports,runtime.statusEntriesPerTarget,id),current=await reader.run(()=>lstat(directory,{bigint:true}));
  if(!measure.present||!current.isDirectory()||current.dev!==original.dev||current.ino!==original.ino)return UNMEASURED_FLEET;
  return{present:true,usedBytes:measure.bytes,entries:measure.entries,partial:measure.partial,source:"walked",recordedAtMs:null};
 }catch{ports.signal.throwIfAborted();return UNMEASURED_FLEET;}
}

/** 📈️ Reads the ledger's status from the disk and, by default, without walking any tree and without taking any lease (it must never wait behind a writer of an image): partitions come from native filesystem measurements of their mounted image, every other size from the size ledger that collections and deep status write, existence from one lstat or readdir. `deep` walks everything under the shared lease of each image, with progress and cancellation, then records what it measured. */
export async function reportCacheLedgerV1(workspace:string,ledger:CacheLedgerV1,given:CacheRunnerPortsV1,partitions:CachePartitionBudgetsV1=budgetPolicy.partitions,only?:ReadonlySet<string>,options:Readonly<{deep:boolean;measureFleetForCollection?:boolean}>={deep:false}):Promise<CacheReportV1>{
 const{images:_images,...quick}=given,ports:CacheRunnerPortsV1=options.deep?given:quick;
 const deep=options.deep,sizes=deep?{version:1 as const,records:{}}:await loadCacheSizesV1(workspace,ledger),fresh:Record<string,CacheSizeRecordV1>={},rows:CachePartitionRowV1[]=[],areaRows:CacheAreaRowV1[]=[],states=new Map<string,Awaited<ReturnType<typeof partitionStateV1>>>(),used=new Map<string,Sized>(),partial=new Map<CacheRootIdV1,boolean>(),selected=(id:string)=>only===undefined||only.has(id),now=ports.now();
 const sized=async(key:string,paths:readonly string[],stage:string):Promise<Sized>=>{
  if(deep){
   let bytes=0,entries=0,isPartial=false,present=false;
   for(const path of paths){const measure=await measureCacheTreeV1(path,ports,runtime.statusEntriesPerTarget,stage);bytes+=measure.bytes;entries+=measure.entries;isPartial=isPartial||measure.partial;present=present||measure.present;}
   if(present)fresh[key]={usedBytes:bytes,partial:isPartial,atMs:now};
   return{present,usedBytes:present?bytes:null,entries,partial:isPartial,source:present?"walked":"unknown",recordedAtMs:null};
  }
  let present=false;for(const path of paths){const reader=cacheImageReaderOfV1(ports.images,path);if(await exists(path,reader)){present=true;break;}}
  if(!present)return MISSING;
  const record=sizes.records[key];
  return record?{present:true,usedBytes:record.usedBytes,entries:0,partial:record.partial,source:"recorded",recordedAtMs:record.atMs}:{present:true,usedBytes:null,entries:0,partial:false,source:"unknown",recordedAtMs:null};
 };
 const matching=async(root:string,pattern:string):Promise<string[]>=>{const matcher=new RegExp(pattern,"u"),reader=cacheImageReaderOfV1(ports.images,root);try{return(await reader.run(()=>readdir(root))).filter(name=>matcher.test(name)).map(name=>join(root,name));}catch(error){if(cacheLeaseRefusedV1(error))throw error;return[];}};
 const totals=new Map<CacheRootIdV1,number>(CACHE_ROOT_IDS_V1.map(root=>[root,0])),count=(root:CacheRootIdV1,size:Sized)=>{totals.set(root,totals.get(root)!+(size.usedBytes??0));partial.set(root,(partial.get(root)??false)||size.partial||size.usedBytes===null);};
 const ahead=new Map<string,Promise<Awaited<ReturnType<typeof partitionStateV1>>>>();
 if(!deep)for(const area of ledger.areas)if(area.kind==="partition"&&selected(area.id)){const pending=partitionStateV1(cacheAreaDirectoryV1(workspace,ledger,area,partitions)!,ports,deep);pending.catch(()=>undefined);ahead.set(area.id,pending);}
 for(const area of ledger.areas.filter(area=>area.kind==="partition"||area.kind==="control"&&area.managed)){
  if(!selected(area.id))continue;
  await ports.progress("status:"+area.id);ports.signal.throwIfAborted();
  const directory=cacheAreaDirectoryV1(workspace,ledger,area,partitions)!,budgetBytes=cacheAreaBudgetBytesV1(ledger,area,partitions);
  if(area.kind==="partition"){
   const state=await(ahead.get(area.id)??partitionStateV1(directory,ports,deep));states.set(directory,state);
   const envelope=await readImageEnvelopeV1(directory,ports.images);
   rows.push({id:area.id,kind:"partition",directory,state:state.state,usedBytes:state.usedBytes,budgetBytes,capacityBytes:state.capacityBytes,partial:state.partial,owner:area.managed!.owner,source:state.usedBytes===null?"unknown":state.walked?"walked":"statfs",recordedAtMs:null,envelopeBytes:envelope,declaredBytes:partitions[area.partition!]!.capacityBytes,recreate:false});
  }else{
   const size=area.managed!.owner==="fleet"&&options.measureFleetForCollection?await measureCollectionFleetV1(directory,area.id,sizes.records[area.id],ports):await sized(area.id,[directory],area.id);
   if(area.managed!.owner==="fleet"&&size.present)count(area.root,size);
   rows.push({id:area.id,kind:"control",directory,state:size.present?"directory":"absent",usedBytes:size.usedBytes,budgetBytes,capacityBytes:null,partial:size.partial,owner:area.managed!.owner,source:size.source,recordedAtMs:size.recordedAtMs,envelopeBytes:null,declaredBytes:null,recreate:false});
  }
 }
 const nested=ledger.areas.filter(area=>area.kind==="nested"&&selected(area.id)).sort((left,right)=>Number("remainder" in (left.budget??{}))-Number("remainder" in (right.budget??{})));
 for(const area of nested){
  await ports.progress("status:"+area.id);ports.signal.throwIfAborted();
  const platform=ports.platform??process.platform,image=cacheAreaImageDirectoryV1(workspace,area,partitions,platform),state=states.get(image)??await partitionStateV1(image,ports,deep),directory=cacheAreaDirectoryV1(workspace,ledger,area,partitions,platform)!,budget=cacheAreaBudgetBytesV1(ledger,area,partitions),remainder=area.budget&&"remainder" in area.budget,owner=area.managed?.owner??null;
  let row:CacheAreaRowV1;
  if(state.state==="detached"||state.state==="absent")row={id:area.id,root:area.root,partition:area.partition!,directory,present:false,measurable:false,usedBytes:null,budgetBytes:budget,entries:0,partial:false,over:false,owner,source:"unknown",recordedAtMs:null};
  else if(remainder){
   const siblings=nested.filter(other=>other.id!==area.id&&cacheAreaImageDirectoryV1(workspace,other,partitions,platform)===image).map(other=>used.get(other.id)),known=siblings.every(row=>row!==undefined&&row.usedBytes!==null),total=state.usedBytes;
   if(total===null||!known)row={id:area.id,root:area.root,partition:area.partition!,directory,present:true,measurable:total!==null,usedBytes:null,budgetBytes:budget,entries:0,partial:false,over:false,owner,source:"unknown",recordedAtMs:null};
   else{
    const own=Math.max(0,total-siblings.reduce((sum,row)=>sum+row!.usedBytes!,0)),stamps=siblings.map(row=>row!.recordedAtMs).filter((value):value is number=>value!==null),recorded=stamps.length>0;
    row={id:area.id,root:area.root,partition:area.partition!,directory,present:true,measurable:true,usedBytes:own,budgetBytes:budget,entries:0,partial:state.partial||siblings.some(row=>row!.partial),over:budget!==null&&own>budget,owner,source:recorded?"recorded":state.walked?"walked":"statfs",recordedAtMs:recorded?Math.min(...stamps):null};
   }
  }else{
   const size=await sized(area.id,area.collect?.units===undefined?[directory]:await matching(directory,area.collect.units),area.id);used.set(area.id,size);
   row={id:area.id,root:area.root,partition:area.partition!,directory,present:size.present,measurable:true,usedBytes:size.usedBytes,budgetBytes:budget,entries:size.entries,partial:size.partial,over:budget!==null&&size.usedBytes!==null&&size.usedBytes>budget,owner,source:size.source,recordedAtMs:size.recordedAtMs};
  }
  areaRows.push(row);
 }
 const retired:CacheEntryRowV1[]=[],undeclared:CacheEntryRowV1[]=[];
 for(const area of ledger.areas.filter(area=>(area.kind==="tree"||area.kind==="control"&&area.collect)&&selected(area.id))){
  await ports.progress("status:"+area.id);ports.signal.throwIfAborted();
  const directory=cacheAreaDirectoryV1(workspace,ledger,area,partitions),budget=cacheAreaBudgetBytesV1(ledger,area,partitions),size=await sized(area.id,directory!==null?[directory]:await matching(cacheRootDirectoryV1(workspace,ledger,area.root),area.pattern!),area.id);
  if(size.present)count(area.root,size);
  areaRows.push({id:area.id,root:area.root,partition:null,directory,present:size.present,measurable:true,usedBytes:size.usedBytes,budgetBytes:budget,entries:size.entries,partial:size.partial,over:budget!==null&&size.usedBytes!==null&&size.usedBytes>budget,owner:area.managed?.owner??null,source:size.source,recordedAtMs:size.recordedAtMs});
 }
 for(const retirement of ledger.retirements){
  if(only&&!only.has("retired"))continue;
  await ports.progress("status:"+retirement.directory);ports.signal.throwIfAborted();
  const size=await sized("retired:"+retirement.root+":"+retirement.directory,[join(cacheRootDirectoryV1(workspace,ledger,retirement.root),...retirement.directory.split("/"))],retirement.directory);
  if(!size.present)continue;
  retired.push({root:retirement.root,path:retirement.root+":"+retirement.directory,kind:"retired",usedBytes:size.usedBytes,entries:size.entries,partial:size.partial,source:size.source,recordedAtMs:size.recordedAtMs});count(retirement.root,size);
 }
 if(!only||only.has("undeclared"))for(const root of cacheRootIdsV1(ledger)){
  for(const entry of await undeclaredEntriesV1(workspace,ledger,root,ports.images)){
   await ports.progress("status:"+entry);ports.signal.throwIfAborted();
   const size=await sized("undeclared:"+root+":"+entry,[join(cacheRootDirectoryV1(workspace,ledger,root),...entry.split("/"))],entry);
   undeclared.push({root,path:root+":"+entry,kind:"undeclared",usedBytes:size.usedBytes,entries:size.entries,partial:size.partial,source:size.source,recordedAtMs:size.recordedAtMs});count(root,size);
  }
 }
 if(deep)await recordCacheSizesV1(workspace,ledger,fresh);
 const roots=cacheRootIdsV1(ledger).map(id=>({id,directory:ledger.roots[id].directory,usedBytes:totals.get(id)!,budgetBytes:ledger.roots[id].maximumBytes,partial:partial.get(id)??false}));
 return{version:1,workspace,generatedAtMs:now,partitions:rows,areas:areaRows,roots,retired,undeclared};
}

/** 🕵️ Lists the root-relative entries nobody declared, descending only through containers of declared homes. */
export async function undeclaredEntriesV1(workspace:string,ledger:CacheLedgerV1,root:CacheRootIdV1,images?:CacheImagesV1):Promise<readonly string[]>{
 const base=cacheRootDirectoryV1(workspace,ledger,root),reader=cacheImageReaderOfV1(images,base),found:string[]=[],pending=[""];
 while(pending.length){
  const prefix=pending.shift()!;let names:string[];try{names=await reader.run(()=>readdir(prefix?join(base,...prefix.split("/")):base));}catch(error){if(cacheLeaseRefusedV1(error))throw error;if(prefix&&(error as NodeJS.ErrnoException).code==="ENOTDIR"){const path=root+":"+prefix;throw Error(cacheTextV1("en","error.container",{path})+"\n"+cacheTextV1("de","error.container",{path}));}continue;}
  for(const name of names.sort()){
   const path=prefix?prefix+"/"+name:name,kind=classifyCachePathV1(ledger,root,path).kind;
   if(kind==="undeclared")found.push(path);else if(kind==="container")pending.push(path);
  }
 }
 return found;
}

/** ⏱️ The longest a removal holds the event loop with direct calls before it yields, far below the 50 ms a lasting process may notice. */
const YIELD_MILLISECONDS=10;

async function unlinkPath(path:string):Promise<void>{
 try{await unlink(path);}
 catch(error){
  const code=(error as NodeJS.ErrnoException).code;if(code==="ENOENT")return;
  if(process.platform!=="win32"||(code!=="EPERM"&&code!=="EACCES"&&code!=="EBUSY"))throw error;
  const info=await lstat(path).catch(failure=>{
   if((failure as NodeJS.ErrnoException).code==="ENOENT")return undefined;
   throw failure;
  });
  if(info===undefined)return;
  if(!info.isFile())throw error;
  if((info.mode&0o200)===0)await chmod(path,(info.mode&0o777)|0o200).catch(()=>{});
  await unlink(path);
 }
}

/** 🗑️ Removes one tree in cancellable batches without ever following a link; a link is unlinked, never entered. It stays on the device of the tree, and before it lists a directory and directly before every batch it unlinks there it proves that the path still leads to the very directory (place, device and file number) its parent listed: a volume met below the tree, a directory exchanged for a link or for another directory and a creator claim end the removal and everything from there on stays; an emptied directory goes by `rmdir`, which takes neither a link nor content. The proof is two direct calls, and a long listing yields the event loop between its parts, because a lasting process removes trees too. Each directory listing, each batch of `removeBatch` files and each emptied directory is one short step under the shared lease of the image: removing a file frees space and never changes the geometry of the image, so the exclusive custody that retires, regrows and detaches an image is not needed, and a reader that holds a removed file keeps its descriptor. */
export async function removeCacheTreeV1(path:string,ports:CacheRunnerPortsV1,stage:string):Promise<void>{
 requireNoWorkV1(path);
 const reader=cacheImageReaderOfV1(ports.images,path);
 let first;try{first=await reader.run(async()=>{const info=await lstat(path);return{info,root:info.isDirectory()?await realpath(path):path};});}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return;throw error;}
 const{info,root}=first;
 if(!info.isDirectory()){await reader.run(()=>unlinkPath(path));return;}
 const deviceOf=(at:string,device:number):number=>ports.deviceOf?.(at,device)??device,device=deviceOf(path,info.dev);
 const boundary=(directory:string):Error=>Error((["en","de"] as const).map(language=>cacheTextV1(language,"gc.boundary",{path:directory})).join(" / "));
 const stays=(directory:string,ino:number):boolean=>{
  let found,real:string;try{found=lstatSync(directory);real=realpathSync.native(directory);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return false;throw error;}
  if(found.isDirectory()&&found.ino===ino&&real===root+directory.slice(path.length)&&deviceOf(directory,found.dev)===device)return true;
  throw boundary(directory);
 };
 const stack:{path:string;ino:number;visited:boolean}[]=[{path,ino:info.ino,visited:false}],tick=ticker(ports,()=>stage);
 while(stack.length){
  await tick();const top=stack[stack.length-1]!;
  if(top.visited){stack.pop();await reader.run(async()=>{await rmdir(top.path).catch(error=>{const code=(error as NodeJS.ErrnoException).code;if(code==="ENOTDIR"||code==="ENOTEMPTY"||code==="EEXIST")throw boundary(top.path);if(code!=="ENOENT")throw error;});});continue;}
  top.visited=true;const files:string[]=[],batch=(index:number)=>Promise.all(files.slice(index,index+runtime.removeBatch).map(unlinkPath));
  await reader.run(async()=>{
   if(!stays(top.path,top.ino))return;
   const listed=await readdir(top.path,{withFileTypes:true});
   if(listed.some(child=>creatorClaim.test(child.name)))throw Error((["en","de"] as const).map(language=>cacheTextV1(language,"gc.held",{path:top.path,holder:"native-creator-claim"})).join(" / "));
   const folders:{path:string;ino:number;visited:boolean}[]=[];let since=performance.now();
   for(const child of listed){
    const at=join(top.path,child.name),row=child.isDirectory()?lstatSync(at,{throwIfNoEntry:false}):undefined;
    if(row?.isDirectory())folders.push({path:at,ino:row.ino,visited:false});else files.push(at);
    if(performance.now()-since>YIELD_MILLISECONDS){await new Promise<void>(resolve=>setImmediate(resolve));since=performance.now();}
   }
   if(!stays(top.path,top.ino)){files.length=0;return;}
   stack.push(...folders);await batch(0);
  });
  for(let index=runtime.removeBatch;index<files.length;index+=runtime.removeBatch){await tick();await reader.run(async()=>{if(stays(top.path,top.ino))await batch(index);});}
 }
}

/** 💽️ The bytes the host volume of a workspace still has free; unreadable is null. */
export function machineHostFreeBytesV1(workspace:string):number|null{return nativeFreeSpaceSyncV1(workspace)?.availableBytes??null;}
/** 💽️ The size of the host volume of a workspace; unknown or unreadable is null. */
export function machineHostTotalBytesV1(workspace:string):number|null{return nativeFreeSpaceSyncV1(workspace)?.totalBytes??null;}

/** 🛡️ Whether a compiler (a native `cargo`, a test runner, `repo cargo`) is active below the Rust image of a workspace: an area of that image is never collected by budget, age or `--reclaim` while one runs, because the files of its build are in it whoever launched it. */
async function rustCompilersActiveV1(workspace:string,ledger:CacheLedgerV1,partitions:CachePartitionBudgetsV1):Promise<boolean>{
 const area=ledger.areas.find(row=>row.id==="rust"),directory=area===undefined?null:cacheAreaDirectoryV1(workspace,ledger,area,partitions);
 if(directory===null)return false;
 const{compilersActiveV1}=await import("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🛡️compilers/🟦️.ts");
 return compilersActiveV1(join(directory,"m"));
}

const fleetControl=(row:CachePartitionRowV1):boolean=>row.kind==="control"&&row.owner==="fleet";
function fleetStateBytesV1(report:CacheReportV1):number{return report.partitions.filter(fleetControl).reduce((bytes,row)=>bytes+(row.usedBytes??0),0);}

/** 🏬️ Counts fixed images and loose usage, protecting recorded fleet state when status or a collection supplies loose bytes. */
export function machineUsesV1(report:CacheReportV1,collection?:Readonly<{usedBytes:number;evictableBytes:number}>):readonly MachineUseV1[]{
 const uses:MachineUseV1[]=report.partitions.filter(row=>row.kind==="partition").map(row=>({id:row.id,usedBytes:row.usedBytes??0,envelopeBytes:row.envelopeBytes??row.capacityBytes,evictableBytes:null}));
 const protectedBytes=fleetStateBytesV1(report),usedBytes=collection===undefined?report.roots.reduce((sum,root)=>sum+root.usedBytes,0):collection.usedBytes+protectedBytes,ordinaryBytes=Math.max(0,usedBytes-protectedBytes);
 uses.push({id:"loose",usedBytes,envelopeBytes:null,evictableBytes:Math.min(ordinaryBytes,collection?.evictableBytes??ordinaryBytes)});
 return uses;
}

/** 📤️ One line of collector output, already localized. */
export type CacheOutputV1=Readonly<{write(line:string):void;language:CacheLanguageV1}>;
/** 🧮️ What a collection did or would do. */
export type CacheCollectionV1=Readonly<{dryRun:boolean;plans:readonly CacheTargetPlanV1[];removed:readonly CacheRemovalV1[];kept:number;failed:readonly Readonly<{target:string;name:string;message:string}>[];freedBytes:number;delegated:readonly Readonly<{owner:string;text:string}>[];machine:MachinePlanV1|null;fleetStatePartial:boolean;sizeUpdates:Readonly<Record<string,CacheSizeRecordV1|null>>;seconds:Readonly<Record<string,number>>}>;

type Resolved=Readonly<{target:CacheTargetV1;base:string;prefix:string[];unusedAgeMs:number|null;loose?:boolean;custody?:"quiet"|"sqlite"|"lease"|"pid";guard?:"snapshot"|"mounts";units?:RegExp;release?:()=>void}>;

function insideBase(base:string,path:string):boolean{const distance=relative(base,path);return distance!==""&&!distance.startsWith(".."+sep)&&distance!==".."&&!isAbsolute(distance);}

async function unitNamesV1(base:string,depth:1|2,ports:CacheRunnerPortsV1):Promise<string[]>{
 const reader=cacheImageReaderOfV1(ports.images,base),children=await reader.run(()=>readdir(base).catch(()=>[] as string[]));
 if(depth===1)return children;
 const names:string[]=[];
 for(const child of children){ports.signal.throwIfAborted();const grandchildren=await reader.run(()=>readdir(join(base,child)).catch(()=>null));if(grandchildren===null)names.push(child);else for(const grandchild of grandchildren)names.push(child+"/"+grandchild);}
 return names;
}

/** 🏷️ Names the live process a unit directory belongs to when its name carries a process id (`(?<pid>…)` in the unit pattern); a process that cannot be signalled still counts as alive. */
export function cachePidHolderV1(name:string,units:RegExp|undefined,ports:Pick<CacheRunnerPortsV1,"alive">):string|undefined{
 const pid=Number(units?.exec(name)?.groups?.pid);
 return Number.isSafeInteger(pid)&&pid>0&&ports.alive(pid)?"pid:"+pid:undefined;
}

/** 🔐️ Names what holds a unit: with `leases`, a snapshot lane lease (`<unit>/<lane-base>/*.lock/owner`) whose process is alive, a creator claim of a native image (see `creatorClaimHolderV1`), or a volume mounted anywhere inside it, which a recursive removal would descend into. A mount table that cannot be read keeps every directory, because only a directory can contain a volume.
 * @see ../../📸️snapshot/🔒️lease/🟦️.ts */
export async function cacheSnapshotHolderV1(unit:string,ports:Pick<CacheRunnerPortsV1,"alive"|"mountPoints"|"platform">,leases:boolean=true):Promise<string|undefined>{
 if(leases){
  let bases:Dirent[];try{bases=await readdir(unit,{withFileTypes:true});}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOTDIR")return "snapshot:unreadable";bases=[];}
  for(const entry of bases){
   if(!entry.isDirectory())continue;const base=join(unit,entry.name);let names:string[];try{names=await readdir(base);}catch{return "snapshot:unreadable";}
   for(const name of names)if(name.endsWith(".lock")){const pid=Number((await readFile(join(base,name,"owner"),"utf8").catch(()=>"")).trim());if(Number.isSafeInteger(pid)&&pid>0&&ports.alive(pid))return "pid:"+pid;}
  }
 }
 const real=await realpath(dirname(unit)).then(parent=>join(parent,basename(unit)),()=>unit),claim=await creatorClaimHolderV1(unit,real);
 if(claim!==undefined)return claim;
 let points:readonly string[];try{points=await(ports.mountPoints?.()??cacheMountPointsV1(ports.platform));}catch{return (await lstat(unit).catch(()=>undefined))?.isDirectory()?"mount:unavailable":undefined;}
 const point=points.find(point=>[unit,real].some(path=>point===path||point.startsWith(path+sep)));
 return point===undefined?undefined:"mount:"+point;
}

async function observe(base:string,names:readonly string[],id:string,custody:"quiet"|"sqlite"|"lease"|"pid",ports:CacheRunnerPortsV1,pattern?:RegExp,guard?:"snapshot"|"mounts",rejectPartial:boolean=false,recentMs?:number):Promise<CacheUnitV1[]>{
 const units:CacheUnitV1[]=[];let current="",table:Promise<readonly string[]>|undefined;const tick=ticker(ports,()=>"scan:"+id+"/"+current),sampled={...ports,mountPoints:()=>table??=ports.mountPoints?.()??cacheMountPointsV1(ports.platform)};
 for(const name of names){
  current=name;await tick();
  const unit=join(base,...name.split("/")),holder=await cacheSnapshotHolderV1(unit,sampled,guard==="snapshot");
  const measure=await measureCacheTreeV1(unit,ports,holder===undefined?runtime.collectEntriesPerUnit:runtime.heldEntriesPerUnit,id,recentMs);
  if(!measure.present)continue;
  const held=(rejectPartial&&measure.partial?"partial":undefined)??holder??(measure.claimed?"native-creator-claim":undefined)??(custody==="lease"?undefined:custody==="pid"?cachePidHolderV1(name,pattern,ports)??await probeCacheHeldV1(measure,ports):await probeCacheHeldV1(measure,ports));
  units.push({name,bytes:measure.bytes,recencyMs:measure.recencyMs,files:measure.entries,...held?{held}:{}});
 }
 return units;
}

/** 🧹️ Plans and, unless asked to only plan, performs the collection: it scans every selected target, takes the area's exclusive lease without waiting, re-checks each unit right before removing it, and never touches a held or recently used one. */
export async function collectCacheV1(workspace:string,ledger:CacheLedgerV1,request:Readonly<{dryRun:boolean;only?:ReadonlySet<string>;except?:ReadonlySet<string>;reclaimBytes?:number;reclaimFiles?:number;inodePressure?:InodePressureV1;machine?:Readonly<{totalBytes:number;source:MachineSourceV1;policy?:MachinePolicyV1}>}>,ports:CacheRunnerPortsV1,output:CacheOutputV1,partitions:CachePartitionBudgetsV1=budgetPolicy.partitions):Promise<CacheCollectionV1>{
 if(request.inodePressure!==undefined){ports.signal.throwIfAborted();if(request.dryRun||request.reclaimBytes!==undefined||request.only?.size!==1||!request.only.has(INODE_PRESSURE_V1.owner)||(ports.inodeFacts??inodePressureFactsV1)(request.inodePressure)===null)throw refuseBuildV1("failed","cache-gc.inode-pressure-volume-or-scope-unavailable");}
 const text=(key:string,variables:Readonly<Record<string,string|number>>={})=>cacheTextV1(output.language,key,variables),selected=(id:string)=>request.except?.has(id)!==true&&(request.only===undefined||request.only.has(id)),resolved:Resolved[]=[],delegated:{owner:string;text:string}[]=[],failed:{target:string;name:string;message:string}[]=[],deferred:{slot:number;owner:string;id:string;partition?:string}[]=[],refused=new Map<string,string>(),seconds:Record<string,number>={},notes:string[]=[],now=ports.now();
 try{
  for(const row of ports.charges?.()??[]){const line=text("gc.charge.refused",{partition:row.partition,receipt:row.receipt,policy:row.policy});refused.set(row.partition,line);output.write(line);}
   for(const area of ledger.areas){
   if(!selected(area.id)&&!(area.partition!==undefined&&selected(area.partition)))continue;
    if(request.except?.has(area.id))continue;
    if(area.partition!==undefined&&refused.has(area.partition)&&(area.collect||area.managed&&area.kind!=="partition"&&area.kind!=="control")){failed.push({target:area.id,name:area.managed?.owner??area.id,message:refused.get(area.partition)!});continue;}
    const began=Date.now();
   if(area.managed&&area.kind!=="partition"&&area.kind!=="control"){
    deferred.push({slot:notes.length,owner:area.managed.owner,id:area.id,...area.partition===undefined?{}:{partition:area.partition}});seconds[area.id]=(Date.now()-began)/1000;notes.push("");
    continue;
   }
   if(!area.collect||area.id==="source-snapshots")continue;
   const directory=cacheAreaDirectoryV1(workspace,ledger,area,partitions);let names:string[]=[],base:string,lease:Readonly<{release():void}>|undefined,heldBy:string|undefined,units:CacheUnitV1[];
   const matcher=area.collect.units===undefined?undefined:new RegExp(area.collect.units,"u");
   try{
    if(directory!==null){base=directory;names=(await unitNamesV1(directory,area.collect.depth??1,ports)).filter(name=>matcher===undefined||matcher.test(name));}
    else{base=cacheRootDirectoryV1(workspace,ledger,area.root);const matcher=new RegExp(area.pattern!,"u"),reader=cacheImageReaderOfV1(ports.images,base);try{names=(await reader.run(()=>readdir(base))).filter(name=>matcher.test(name));}catch(error){if(cacheLeaseRefusedV1(error))throw error;names=[];}}
    lease=area.collect.custody==="lease"?await ports.exclusive(area.collect.lease!):undefined;heldBy=area.collect.custody==="lease"&&!lease?area.collect.lease!:area.partition==="rust"&&await rustCompilersActiveV1(workspace,ledger,partitions)?"cargo build":undefined;
    units=heldBy?[]:await observe(base,names,area.id,area.collect.custody,ports,matcher,area.collect.guard,request.inodePressure!==undefined,area.collect.quietMs);
   }catch(error){
    lease?.release();
    if(ports.signal.aborted||!cacheLeaseRefusedV1(error))throw error;
    notes.push(text("gc.held",{path:area.id,holder:"image:"+(area.partition??area.id)}));continue;
   }
   resolved.push({target:{id:area.id,kind:"area",budgetBytes:cacheAreaBudgetBytesV1(ledger,area,partitions),unusedAgeMs:area.collect.unusedAgeMs,quietMs:area.collect.quietMs,...heldBy?{heldBy}:{},...area.collect.pressure==="pinned"?{pinned:true as const}:{},units},base,prefix:[],unusedAgeMs:area.collect.unusedAgeMs,loose:area.kind==="tree"||area.kind==="control",custody:area.collect.custody,...area.collect.guard?{guard:area.collect.guard}:{},...matcher?{units:matcher}:{},...lease?{release:()=>lease.release()}:{}});
   if(heldBy)notes.push(text("gc.held",{path:area.id,holder:heldBy}));
    seconds[area.id]=(Date.now()-began)/1000;
  }
  if(request.only===undefined||request.only.has("retired"))for(const retirement of ledger.retirements){
   const base=join(cacheRootDirectoryV1(workspace,ledger,retirement.root),...retirement.directory.split("/"));let names:string[];
   const reader=cacheImageReaderOfV1(ports.images,base);try{names=await reader.run(()=>readdir(base));}catch{continue;}
   resolved.push({target:{id:retirement.root+":"+retirement.directory,kind:"retired",budgetBytes:null,unusedAgeMs:0,quietMs:retirement.quietMs,units:await observe(base,names,retirement.directory,"quiet",ports,undefined,undefined,false,retirement.quietMs)},base,prefix:[],unusedAgeMs:0});
  }
  if(ledger.strays!==undefined&&(request.only===undefined||request.only.has("retired"))){
   const found=await(ports.strays?.(workspace,ledger)??cacheStrayRootsV1(workspace,ledger,ports.signal)),mounts=found.length?await(ports.mountPoints?.()??cacheMountPointsV1(ports.platform)).catch(()=>undefined):[];
   if(found.length)notes.push(ledger.strays.reason[output.language]);
   for(const stray of found){
    ports.signal.throwIfAborted();
    const base=join(workspace,...stray.split("/")),reader=cacheImageReaderOfV1(ports.images,base),real=await reader.run(()=>realpath(base).catch(()=>base)),mounted=mounts===undefined?"unavailable":mounts.find(point=>[base,real].some(path=>point===path||point.startsWith(path+sep)));
    if(mounted!==undefined){notes.push(text("gc.held",{path:"stray:"+stray,holder:"mount:"+mounted}));continue;}
    if(!(await reader.run(()=>lstat(base).catch(()=>undefined)))?.isDirectory())continue;
    for(const unit of await observe(base,await reader.run(()=>readdir(base).catch(()=>[] as string[])),"stray:"+stray,"quiet",ports))notes.push(text("gc.unknown",{path:stray+"/"+unit.name,size:formatCacheBytesV1(unit.bytes),age:Math.max(0,Math.floor((now-unit.recencyMs)/3600000)),marked:await reader.run(()=>cacheDirectoryTaggedV1(join(base,unit.name)))?text("gc.unknownMarked"):""}));
   }
  }
  let namedOnlyBytes=0;const namedOnly:Record<string,CacheSizeRecordV1>={};
  if(request.only===undefined||request.only.has("undeclared"))for(const root of cacheRootIdsV1(ledger)){
   const base=cacheRootDirectoryV1(workspace,ledger,root),names=await undeclaredEntriesV1(workspace,ledger,root,ports.images),reader=cacheImageReaderOfV1(ports.images,base);
   const mounts=names.length?await(ports.mountPoints?.()??cacheMountPointsV1(ports.platform)).catch(()=>undefined):[];
   for(const unit of await observe(base,names,root+":undeclared","quiet",ports)){
    ports.signal.throwIfAborted();
    const empty=await reader.run(()=>removeEmptyUnknownFolderV1(join(base,...unit.name.split("/")),{mounts,olderThanMs:ledger.roots[root].undeclaredUnusedAgeMs,nowMs:now,dryRun:request.dryRun,...root==="host"?{keptDotName:unit.name}:{}}));
    if(empty!=="kept"){notes.push(text(empty==="removed"?"gc.emptyRemoved":"gc.emptyWould",{path:root+":"+unit.name}));continue;}
    namedOnlyBytes+=unit.bytes;namedOnly["undeclared:"+root+":"+unit.name]={usedBytes:unit.bytes,partial:false,atMs:now};
    notes.push(text("gc.unknown",{path:root+":"+unit.name,size:formatCacheBytesV1(unit.bytes),age:Math.max(0,Math.floor((now-unit.recencyMs)/3600000)),marked:await reader.run(()=>cacheDirectoryTaggedV1(join(base,...unit.name.split("/"))))?text("gc.unknownMarked"):""}));
   }
  }
  const updates:Record<string,CacheSizeRecordV1|null>={...namedOnly};
  let machine:MachinePlanV1|null=null,fleetStatePartial=false,targets=resolved.map(row=>row.target);
  if(request.machine){
   const report=await reportCacheLedgerV1(workspace,ledger,ports,partitions,undefined,{deep:false,measureFleetForCollection:true}),fleet=report.partitions.filter(fleetControl);
   for(const row of fleet)updates[row.id]=row.usedBytes===null?null:{usedBytes:row.usedBytes,partial:row.partial,atMs:row.recordedAtMs??report.generatedAtMs};
   fleetStatePartial=fleet.some(row=>row.state!=="absent"&&(row.usedBytes===null||row.partial));
   if(fleetStatePartial)notes.push(text("machine.gc.fleetIncomplete"));
   else{
    const first=planCacheCollectionV1(targets,now),retained=new Map(first.map(plan=>[plan.id,plan.retainedBytes])),members=resolved.filter(row=>row.loose&&row.target.kind==="area"),looseBytes=resolved.filter(row=>row.loose).reduce((sum,row)=>sum+(retained.get(row.target.id)??0),namedOnlyBytes);
    const evictableBytes=resolved.filter(row=>row.loose&&row.target.heldBy===undefined&&!row.target.pinned).reduce((sum,row)=>sum+row.target.units.filter(unit=>unit.held===undefined&&now-unit.recencyMs>=row.target.quietMs).reduce((inner,unit)=>inner+unit.bytes,0),0);
    machine=planMachineBudgetV1({totalBytes:request.machine.totalBytes,hostFreeBytes:machineHostFreeBytesV1(workspace),hostTotalBytes:machineHostTotalBytesV1(workspace),uses:machineUsesV1(report,{usedBytes:looseBytes,evictableBytes})},request.machine.policy);
    const quota=machine.stores.find(store=>store.id==="loose");
    if(quota){
     const split=splitMachineBudgetV1(Math.max(0,quota.contentLimitBytes-fleetStateBytesV1(report)),members.map(row=>({id:row.target.id,weight:Math.max(1,row.target.budgetBytes??retained.get(row.target.id)??1),floor:0,demand:retained.get(row.target.id)??0})),false);
     const tightened:CacheTargetV1[]=[];
     for(const target of targets){
      const share=split.get(target.id),row=resolved.find(candidate=>candidate.target===target);
      if(share===undefined||row===undefined||share>=(target.budgetBytes??Infinity)){tightened.push(share===undefined?target:{...target,budgetBytes:Math.min(target.budgetBytes??Infinity,share)});continue;}
      if(row.custody!=="quiet"){tightened.push({...target,budgetBytes:share});continue;}
      if(!await cacheImageReaderOfV1(ports.images,row.base).run(()=>(ports.atimeReliable??cacheAtimeReliableV1)(row.base))){tightened.push(target);notes.push(text("machine.gc.atime",{id:target.id}));continue;}
      tightened.push({...target,budgetBytes:share,quietMs:Math.max(target.quietMs,runtime.quotaQuietMs)});
     }
     targets=tightened;
     notes.push(text("machine.gc.quota",{quota:formatCacheBytesV1(quota.contentLimitBytes),over:formatCacheBytesV1(quota.excessBytes)}));
    }
    for(const line of formatMachinePlanV1(output.language,machine,request.machine.source))notes.push(line);
   }
  }
  await ports.images?.settle();
  for(const row of deferred){
   let answer:string|undefined;const began=Date.now(),first=row.partition===undefined?undefined:refused.get(row.partition);
    if(first!==undefined){failed.push({target:row.id,name:row.owner,message:first});notes[row.slot]="";continue;}
   try{answer=ports.delegate?await ports.delegate(row.owner,row.id,request.dryRun,output.language,{machine,selected:request.only!==undefined,exactSelection:request.only?.size===1&&request.only.has(row.id),reclaimBytes:request.reclaimBytes??0,signal:ports.signal}):undefined;}catch(error){if(ports.signal.aborted)throw error;const message=String((error as Error).message??error);failed.push({target:row.id,name:row.owner,message});if(row.partition!==undefined&&/\binvalid caching\.storage\./u.test(message))refused.set(row.partition,message);}finally{seconds[row.id]=(seconds[row.id]??0)+(Date.now()-began)/1000;}
   if(answer!==undefined){delegated.push({owner:row.owner,text:answer});notes[row.slot]=text("gc.owner",{owner:row.owner,text:answer});}else notes[row.slot]=text("gc.managed",{id:row.id,owner:row.owner});
  }
  const normalPlans=planCacheCollectionV1(targets,now,request.reclaimBytes??0,request.reclaimFiles??0),plans=request.inodePressure===undefined?normalPlans:inodePressurePlansV1(targets,normalPlans,now),removed:CacheRemovalV1[]=[],gone=new Map<string,number>(),goneNames=new Set<string>();let kept=0,freed=0;
  output.write(text("gc.start",{count:plans.length,mode:text(request.dryRun?"gc.mode.plan":"gc.mode.apply")}));
  for(const note of notes)output.write(note);
  for(const[index,plan]of plans.entries()){
   const row=resolved[index]!,quietMs=targets[index]!.quietMs;ports.signal.throwIfAborted();
   for(const unit of plan.kept){kept++;output.write(unit.reason==="held"?text("gc.held",{path:plan.id+"/"+unit.name,holder:row.target.units.find(candidate=>candidate.name===unit.name)?.held??row.target.heldBy??"?"}):text("gc.quiet",{path:plan.id+"/"+unit.name,minutes:Math.round(quietMs/60000)}));}
   let shown=0,hiddenCount=0,hiddenBytes=0;
   const announce=(line:string,bytes:number):void=>{if(shown<runtime.listedRemovalsPerTarget){shown++;output.write(line);}else{hiddenCount++;hiddenBytes+=bytes;}};
   for(const removal of plan.removals){
    ports.signal.throwIfAborted();
    if(request.inodePressure!==undefined){const free=(ports.inodeFacts??inodePressureFactsV1)(request.inodePressure);if(free===null||free>=request.inodePressure.floor)break;}
    const path=resolve(row.base,...removal.name.split("/")),reason=formatCacheReasonV1(output.language,removal.reason,row.unusedAgeMs),label=plan.id+"/"+removal.name;
    if(!insideBase(resolve(row.base),path)){failed.push({target:plan.id,name:removal.name,message:text("error.refused",{path:label})});continue;}
    if(request.dryRun){removed.push(removal);freed+=removal.bytes;announce(text("gc.would",{path:label,bytes:formatCacheBytesV1(removal.bytes),reason}),removal.bytes);continue;}
    const unit=row.target.units.find(candidate=>candidate.name===removal.name)!;let again:CacheMeasureV1,held:string|undefined,boundary:InodeBoundaryV1|undefined;
    if(request.inodePressure!==undefined){if(plan.id!==INODE_PRESSURE_V1.owner)break;try{boundary=(ports.inodeBoundary??inodePressureBoundaryV1)(request.inodePressure,row.base,path);}catch{continue;}}
    try{
     again=await measureCacheTreeV1(path,ports,runtime.collectEntriesPerUnit,plan.id);
     if(!again.present)continue;
     held=await cacheSnapshotHolderV1(path,ports,row.guard==="snapshot")??(again.claimed?"native-creator-claim":undefined)??await probeCacheHeldV1(again,ports)??(row.custody==="pid"?cachePidHolderV1(removal.name,row.units,ports):undefined);
    }catch(error){if(ports.signal.aborted||!cacheLeaseRefusedV1(error))throw error;failed.push({target:plan.id,name:removal.name,message:String((error as Error).message??error)});continue;}
    if(held||request.inodePressure!==undefined&&again.partial||ports.now()-again.recencyMs<quietMs||again.recencyMs>unit.recencyMs){kept++;output.write(held?text("gc.held",{path:label,holder:held}):text("gc.changed",{path:label}));continue;}
    if(request.inodePressure!==undefined){const free=(ports.inodeFacts??inodePressureFactsV1)(request.inodePressure);if(free===null||free>=request.inodePressure.floor)break;boundary!();}
    announce(text("gc.remove",{path:label,bytes:formatCacheBytesV1(removal.bytes),reason}),removal.bytes);
    try{if(request.inodePressure===undefined)await removeCacheTreeV1(path,ports,"remove:"+label);else{const progress=ticker(ports,()=>"remove:"+label);await cacheImageReaderOfV1(ports.images,path).run(()=>removeInodePressureUnitV1({unit:path,device:request.inodePressure!.device,boundary:boundary!,signal:ports.signal,maximumEntries:runtime.collectEntriesPerUnit,progress}));}removed.push(removal);freed+=removal.bytes;gone.set(plan.id,(gone.get(plan.id)??0)+removal.bytes);goneNames.add(plan.id+"/"+removal.name);}
    catch(error){if(ports.signal.aborted||request.inodePressure!==undefined)throw error;failed.push({target:plan.id,name:removal.name,message:String((error as Error).message??error)});}
   }
   if(hiddenCount)output.write(text("gc.more",{id:plan.id,count:hiddenCount,bytes:formatCacheBytesV1(hiddenBytes)}));
   if(!request.dryRun&&row.target.kind==="retired"&&plan.removals.length===row.target.units.length&&!failed.some(item=>item.target===plan.id)){const reader=cacheImageReaderOfV1(ports.images,row.base);await reader.run(()=>rmdir(row.base).catch(()=>{}));}
  }
  for(const[id,value]of Object.entries(seconds))output.write(text("gc.seconds",{id,seconds:value.toFixed(1)}));
  output.write(text(request.dryRun?"gc.summary.plan":"gc.summary.apply",{count:removed.length,bytes:formatCacheBytesV1(freed),kept}));
  const at=ports.now(),record=(bytes:number)=>({usedBytes:Math.max(0,bytes),partial:false,atMs:at});
  for(const[index,plan]of plans.entries()){
   const row=resolved[index]!;if(row.target.heldBy!==undefined)continue;
   if(row.target.kind==="area")updates[row.target.id]=record(plan.totalBytes-(gone.get(plan.id)??0));
   else if(row.target.kind==="retired"){if(!row.target.id.startsWith("stray:"))updates["retired:"+row.target.id]=row.target.units.every(unit=>goneNames.has(plan.id+"/"+unit.name))?null:record(plan.totalBytes-(gone.get(plan.id)??0));}
   else for(const unit of row.target.units)updates["undeclared:"+row.target.id.slice(0,row.target.id.indexOf(":"))+":"+unit.name]=goneNames.has(plan.id+"/"+unit.name)?null:record(unit.bytes);
  }
  if(!request.dryRun)await recordCacheSizesV1(workspace,ledger,updates);
  return Object.freeze({dryRun:request.dryRun,plans,removed,kept,failed,freedBytes:freed,delegated,machine,fleetStatePartial,sizeUpdates:Object.freeze(updates),seconds:Object.freeze(seconds)});
 }finally{for(const row of resolved)try{row.release?.();}catch{}}
}
