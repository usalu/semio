import orphanSchema from "../../../🧹️cache-gc/🧟️orphan-state-roots/🧬️schema/🔣️.json" with {type:"json"};
import recoverySchema from "../../🧹️disk-recovery/🧬️schema/🔣️.json" with {type:"json"};
import {bootstrapRepoCommandV1,type RepoExecutableV1} from "../../../📥️caller/🚪️command/🟦️.ts";
import {spawn} from "node:child_process";
import {appendFileSync,existsSync,mkdirSync,readFileSync,readdirSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {nativeStatfsSyncV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {homedir,setPriority} from "node:os";
import {dirname,join} from "node:path";
import {machinePathV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {createInterface} from "node:readline";
import {ownProcessIdentityV1,processPidExistsV1,processRecordAliveV1} from "../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {hostCapacityDirectoryV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import {liveIdleCollectorV1} from "../../../🧹️cache-gc/🛌️idle/🔒️single/🟦️.ts";
import {cacheAreaDirectoryV1,cacheLedgerV1,cacheRootDirectoryV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {machinePolicyV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🎚️machine/🟦️.ts";
import {graphCollectorEnvironmentV1} from "../../../🧹️cache-gc/🚀️launch/🟦️.ts";
import {repositoryCacheBudgetV1} from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import {hostAllocationV1} from "../../../🧹️cache-gc/🏃️runner/🟦️.ts";
import {measureNativeImageShardFreeV1,nativeImageShardFoldV1,nativeImageShardLayoutsV1,nativeImageShardPartitionOfV1,readNativeImageShardLedgerV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
import {nativeFreeSpaceSyncV1,nativeImageBackingFilenameV1,nativePartitionOfV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {nativeStorageMountedAtV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/📋️contract/🟦️.ts";
import {casHomeOfV1} from "../../../🗄️cas/⌨️command/🟦️.ts";
import {casMeasuredPathV1,measureCasPartitionV1} from "../../../🗄️cas/🌡️partition/🟦️.ts";
import {readFreeSpaceV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🆓️free-space/🟦️.ts";
import {casRootV1} from "../../../🗄️cas/🗃️store/🟦️.ts";
import {nativeRepoLayoutV1} from "../../../../../💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs";
import {DISK_WATERMARK_POLICY_V1,diskWatermarkStatePathV1,diskWatermarkTextV1,DISK_WATERMARK_DISPATCHER_FILE_V1,type DiskWatermarkRoleV1,type DiskWatermarkDispatcherV1,readDiskWatermarkOverrideV1,diskHostBoundV1,type DiskImageFactsV1,type DiskWatermarkFactsV1,type DiskWatermarkOverrideV1,type DiskWatermarkPolicyV1} from "../🟦️.ts";
import {isDiskWatermarkStateV1} from "../🟦️.ts";
import {createDiskWatermarkV1,type DiskWatermarkControllerV1,type DiskWatermarkRunRequestV1} from "../🎛️controller/🟦️.ts";
import {diskReliefScopeV1,enableDiskReliefV1,pendingDiskReliefV1,publishDiskReliefAuthorityV1} from "../📬️relief/🟦️.ts";

/** 🔒️ Takes the host-wide lease of the disk reclaim: a file created exclusively that names the process (pid and start) that holds it, so a second warden or a handover never runs a second reclaim; a lease of a process that is gone is taken over. Answers the release, or undefined while a live process holds it. */
export function takeDiskWatermarkLeaseV1(path:string,self:Readonly<{pid:number;startMs:number}>=ownProcessIdentityV1(),alive:(pid:number,startMs:number)=>boolean=processRecordAliveV1,childAlive:(pid:number)=>boolean=processPidExistsV1):(()=>void)|undefined{
 mkdirSync(dirname(path),{recursive:true});
 for(let attempt=0;attempt<3;attempt++){
  try{
   writeFileSync(path,JSON.stringify({pid:self.pid,startMs:self.startMs}),{flag:"wx"});
   return()=>{try{const held=JSON.parse(readFileSync(path,"utf8")) as {pid?:number};if(held.pid===self.pid)rmSync(path,{force:true});}catch{}};
  }catch{}
  try{const held=JSON.parse(readFileSync(path,"utf8")) as {pid?:unknown;startMs?:unknown;childPid?:unknown};if(typeof held.pid==="number"&&typeof held.startMs==="number"&&(alive(held.pid,held.startMs)||typeof held.childPid==="number"&&held.childPid>1&&childAlive(held.childPid)))return undefined;}catch{}
  rmSync(path,{force:true});
 }
 return undefined;
}

/** 🌡️ The free space the watermarks judge: the volume with the least free bytes of the places the build system fills on this machine (the host cache store and the workspace with its cache images); undefined when none is measurable. */
export function measureDiskWatermarkFactsV1(paths:readonly string[],measure:(path:string)=>DiskWatermarkFactsV1|undefined=measureDiskPartitionFactsV1):DiskWatermarkFactsV1|undefined{
 let worst:DiskWatermarkFactsV1|undefined,fewest:DiskWatermarkFactsV1|undefined;
 for(const path of paths){
  const found=measure(path);
  if(found===undefined)continue;
  if(worst===undefined||found.freeBytes<worst.freeBytes)worst=found;
  if(found.freeFiles!==undefined&&(fewest===undefined||found.freeFiles<fewest.freeFiles!))fewest=found;
 }
 return worst===undefined||fewest===undefined?worst:{partition:worst.partition,totalBytes:worst.totalBytes,freeBytes:worst.freeBytes,totalFiles:fewest.totalFiles!,freeFiles:fewest.freeFiles!};
}

/** 📇️ The partition of a path with its file slots: the byte facts of the cache partition and the free inodes of the statfs of the same path (none where the volume has no inode table: NTFS, APFS, btrfs and network shares count as unlimited). @see ../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🆓️free-space/🟦️.ts */
export function measureDiskPartitionFactsV1(path:string):DiskWatermarkFactsV1|undefined{
 const found=measureCasPartitionV1(path);
 if(found===undefined)return undefined;
 const space=readFreeSpaceV1(casMeasuredPathV1(path),{nearest:true});
 return{partition:found.partition,totalBytes:found.totalBytes,freeBytes:found.freeBytes,...space.known&&space.freeInodes!==null&&space.totalInodes!==undefined?{totalFiles:space.totalInodes,freeFiles:space.freeInodes}:{}};
}

/** 🖼️ The cache images of a workspace as the watermarks judge them, every image on its own: for each watched partition whose image is mounted, the home image and every live shard image (`rust/q90be4b`, listed in the shard ledger of the partition) with its size, the bytes free inside it and the host blocks its backing file holds (`allocatedBytes`, the sparse file's blocks); a shard carries its `partition`. An image that is not mounted or not measurable is left out. */
export function measureDiskImageFactsV1(workspace:string,partitions:readonly string[]=DISK_WATERMARK_POLICY_V1.images.partitions,ports:Readonly<{directoryOf?:(workspace:string,partition:string)=>Readonly<{directory:string;capacityBytes:number}>|undefined;mountedFreeBytes?:(directory:string)=>number|undefined;allocatedBytes?:(directory:string)=>number|null;sizeBytes?:(directory:string)=>number|undefined;shards?:(directory:string)=>readonly Readonly<{id:string;capacityBytes:number;freeBytes:number;allocatedBytes:number}>[]|undefined}>={}):readonly DiskImageFactsV1[]{
 const directoryOf=ports.directoryOf??((root,partition)=>(repositoryCacheBudgetV1(root).partitions as Readonly<Record<string,{directory:string;capacityBytes:number}|undefined>>)[partition]);
 const mountedFree=ports.mountedFreeBytes??((directory:string)=>{try{const mount=join(directory,"m"),native=nativePartitionOfV1(mount);if(native?.directory===directory?!native.attached:statSync(mount).dev===statSync(directory).dev)return undefined;return nativeFreeSpaceSyncV1(mount)?.availableBytes;}catch{return undefined;}});
 const sizeOf=ports.sizeBytes??((directory:string)=>{try{return nativeStorageMountedAtV1(directory)?statSync(join(directory,nativeImageBackingFilenameV1())).size:undefined;}catch{return undefined;}});
 const shardsOf=ports.shards??((directory:string)=>{
  try{
   if(nativeImageShardPartitionOfV1(join(directory,"m"))!==directory)return undefined;
   const live=nativeImageShardFoldV1(readNativeImageShardLedgerV1(directory));
   if(live.size===0)return undefined;
   const rows:{id:string;capacityBytes:number;freeBytes:number;allocatedBytes:number}[]=[];
   for(const layout of nativeImageShardLayoutsV1(directory,live)){const measured=measureNativeImageShardFreeV1(layout);if(measured!==undefined)rows.push({id:layout.id,capacityBytes:measured.capacityBytes,freeBytes:Math.max(0,measured.capacityBytes-measured.usedBytes),allocatedBytes:measured.allocatedBytes});}
   return rows;
  }catch{return undefined;}
 });
 const rows:DiskImageFactsV1[]=[];
 for(const partition of partitions){
  const row=directoryOf(workspace,partition);
  if(row===undefined)continue;
  const free=mountedFree(row.directory);
  if(free===undefined)continue;
  const shards=shardsOf(row.directory);
  if(shards!==undefined){for(const shard of shards)rows.push(shard.id==="home"?{id:partition,capacityBytes:shard.capacityBytes,freeBytes:shard.freeBytes,allocatedBytes:shard.allocatedBytes}:{id:`${partition}/${shard.id}`,partition,capacityBytes:shard.capacityBytes,freeBytes:shard.freeBytes,allocatedBytes:shard.allocatedBytes});continue;}
  const capacityBytes=sizeOf(row.directory)??row.capacityBytes,allocated=(ports.allocatedBytes??hostAllocationV1)(row.directory);
  rows.push({id:partition,capacityBytes,freeBytes:Math.min(free,capacityBytes),...allocated===null?{}:{allocatedBytes:allocated}});
 }
 return rows;
}

/** 🪢️ The facts with `hostBound` set when the volume is the mount of a floor sparse image that the host bounds (`diskHostBoundV1`); the facts unchanged when it is not, or when the backing or the host cannot be measured. */
export function markDiskHostBoundV1(facts:DiskWatermarkFactsV1|undefined,policy:DiskWatermarkPolicyV1,home:string,ports:Readonly<{backing?:(path:string)=>Readonly<{size:number;blocks:number}>|undefined;hostFreeBytes?:(path:string)=>number|undefined}>={}):DiskWatermarkFactsV1|undefined{
 if(facts===undefined)return undefined;
 const backingOf=ports.backing??((path:string)=>{try{const row=statSync(path);return row.isFile()?{size:row.size,blocks:row.blocks}:undefined;}catch{return undefined;}});
 const hostOf=ports.hostFreeBytes??((path:string)=>{try{const row=nativeStatfsSyncV1(path);return Number(row.bavail)*row.bsize;}catch{return undefined;}});
 const host=hostOf(home);
 if(host===undefined)return facts;
 for(const image of policy.floor.sparseImages){
  const backing=backingOf(image.backing.replace("{home}",home));
  if(backing===undefined)continue;
  if(diskHostBoundV1({partition:facts.partition,mounts:[image.mount.replace("{home}",home)],hostFreeBytes:host,capacityBytes:backing.size,allocatedBytes:backing.blocks*512}))return{...facts,hostBound:true};
 }
 return facts;
}

/** 🪶️ The sparse images of the floor policy outside the cache partitions (the snapshot overlay volume, the shared object store) as the lookahead sees them: the logical size of the backing file is the capacity it may still claim from the host, the blocks it holds are what it already took, and the bytes free inside come from its mounted volume; an image that is absent or not mounted is left out. @see ../🔣️.json */
export function measureSparseImageFactsV1(policy:DiskWatermarkPolicyV1,home:string,ports:Readonly<{backing?:(path:string)=>Readonly<{size:number;blocks:number}>|undefined;freeBytes?:(mount:string)=>number|undefined}>={}):readonly DiskImageFactsV1[]{
 const backingOf=ports.backing??((path:string)=>{try{const row=statSync(path);return row.isFile()?{size:row.size,blocks:row.blocks}:undefined;}catch{return undefined;}});
 const freeOf=ports.freeBytes??((mount:string)=>{try{if(statSync(mount).dev===statSync(dirname(mount)).dev)return undefined;const row=nativeStatfsSyncV1(mount);return Number(row.bavail)*row.bsize;}catch{return undefined;}});
 const rows:DiskImageFactsV1[]=[];
 for(const image of policy.floor.sparseImages){
  const backing=backingOf(image.backing.replace("{home}",home)),free=freeOf(image.mount.replace("{home}",home));
  if(backing===undefined||free===undefined)continue;
  rows.push({id:image.id,capacityBytes:backing.size,freeBytes:Math.min(free,backing.size),allocatedBytes:backing.blocks*512});
 }
 return rows;
}

/** 🔎️ The fingerprint of what a host pass of one level may remove: for every area the pass is limited to (`levels.soft.areas` for a soft pass, `workerAreas` for the hard pass of a worker that collects no build cache) the modification time and the entry count of its directory, so a new collectable item changes it while nothing else does; an area whose directory does not exist counts as empty, an unreadable one and a pass that is not limited to areas (the hard pass of the coordinator) leave it unknown (`undefined`: unknown is never quiet). The files inside an existing entry are not read: their growth shows as a fall of the free space. @see ../🔣️.json */
export function measureDiskCollectableV1(workspace:string,level:"soft"|"hard",role:DiskWatermarkRoleV1,policy:DiskWatermarkPolicyV1,ports:Readonly<{directory?:(workspace:string,id:string)=>string|null|undefined;stat?:(directory:string)=>Readonly<{mtimeMs:number;entries:number}>|null|undefined}>={}):string|undefined{
 const ids=level==="soft"?policy.levels.soft.areas:role==="worker"&&!policy.workerBuildCaches?policy.workerAreas:undefined;
 if(ids===undefined||ids.length===0)return undefined;
 const ledger=cacheLedgerV1(),directoryOf=ports.directory??((root:string,id:string)=>{try{const area=ledger.areas.find(row=>row.id===id);return area===undefined?undefined:cacheAreaDirectoryV1(root,ledger,area);}catch{return undefined;}});
 const statOf=ports.stat??((directory:string)=>{try{return{mtimeMs:statSync(directory).mtimeMs,entries:readdirSync(directory).length};}catch(error){return (error as NodeJS.ErrnoException).code==="ENOENT"?null:undefined;}});
 const parts:string[]=[];
 for(const id of ids){
  const directory=directoryOf(workspace,id);
  if(directory===undefined)return undefined;
  if(directory===null){parts.push(id+":-");continue;}
  const row=statOf(directory);
  if(row===undefined)return undefined;
  parts.push(row===null?id+":-":`${id}:${row.mtimeMs}:${row.entries}`);
 }
 return parts.join("|");
}

/** 🧾️ The size at which the reclaim log is cut back to its newest part. */
const RECLAIM_LOG_MAXIMUM_BYTES_V1=1048576,RECLAIM_LOG_KEEP_BYTES_V1=262144;

/** 🚪️ The executable of a reclaim: an explicit command stays explicit, otherwise the verified installed dispatcher the launcher of the warden recorded (never whatever `repo` a stale PATH names first), and without either the reclaim is refused at once with a typed line instead of failing silently at the hard watermark. */
export function diskWatermarkRepoCommandV1(command:RepoExecutableV1|undefined,verified:()=>string|undefined):RepoExecutableV1{
 if(command!==undefined)return command;
 const dispatcher=verified();
 if(dispatcher===undefined||dispatcher==="")throw Error(diskWatermarkTextV1("dispatcherMissing","both"));
 return[dispatcher];
}

/** 🎭️ The role of this machine from its origin record (`.cache/f/identity/registration.json`): the coordinator holds the admin key, anything else, a missing or an unreadable record is a worker. */
export function diskWatermarkRoleV1(workspace:string):DiskWatermarkRoleV1{
 try{
  const record=JSON.parse(readFileSync(machinePathV1(workspace,".cache","f","identity","registration.json"),"utf8")) as {keys?:Record<string,unknown>};
  return typeof record.keys?.admin==="string"&&record.keys.admin!==""?"coordinator":"worker";
 }catch{return "worker";}
}

/** 🏠️ The native public entry of the user installation, or nothing when it cannot be told. */
export function nativeRepoEntryV1(home:string=homedir(),platform:NodeJS.Platform=process.platform,local:string=process.env.LOCALAPPDATA??""):string|undefined{
 try{return nativeRepoLayoutV1(platform,home,local).executable;}catch{return undefined;}
}

/** 🔎️ The verified installed dispatcher: the one the environment names when it exists, else the native public entry of the user installation when it exists, else nothing; a path that does not exist is never trusted. */
export function verifiedRepoDispatcherV1(environment:Readonly<Record<string,string|undefined>>,native:()=>string|undefined,exists:(path:string)=>boolean=existsSync):string|undefined{
 const named=environment.SEMIO_REPO_BINARY;
 if(named!==undefined&&named!==""&&exists(named))return named;
 const entry=native();
 return entry!==undefined&&exists(entry)?entry:undefined;
}

/** 🧾️ Records the dispatcher of the warden beside its state (schema `Dispatcher`): the path, or the typed finding `dispatcher-missing`, written atomically so the attestation can name it. */
export function publishDiskWatermarkDispatcherV1(directory:string,dispatcher:string|undefined,now:()=>number=Date.now):DiskWatermarkDispatcherV1{
 const record:DiskWatermarkDispatcherV1=dispatcher===undefined?{version:1,atMs:now(),finding:"dispatcher-missing"}:{version:1,atMs:now(),dispatcher};
 mkdirSync(directory,{recursive:true});
 const file=join(directory,DISK_WATERMARK_DISPATCHER_FILE_V1),temporary=`${file}.${process.pid}.tmp`;
 writeFileSync(temporary,JSON.stringify(record));renameSync(temporary,file);
 return record;
}

/** 🚚️ Runs one reclaim as `repo cache gc …` of this workspace in a child of this process (the same entry the idle compaction uses): a soft reclaim at low scheduling priority, a hard one at normal; every output line is a progress line and the signal ends it with SIGTERM, which the reclaim answers by leaving its images whole. */
export function runDiskWatermarkReclaimV1(input:Readonly<{workspace:string;environment:Readonly<Record<string,string|undefined>>;command?:RepoExecutableV1;log?:string;now?:()=>number}>,request:DiskWatermarkRunRequestV1):Promise<Readonly<{exitCode:number|null}>>{
 return new Promise((accept,reject)=>{
  const ledger=request.arguments[0]==="cache"&&request.arguments[1]==="gc";
  const [command,args,env]=bootstrapRepoCommandV1(input.workspace,request.arguments,{...graphCollectorEnvironmentV1(input.environment),...request.environment,...ledger?{[recoverySchema.definitions.Policy.const.environmentChild]:"1"}:{}},diskWatermarkRepoCommandV1(input.command,()=>verifiedRepoDispatcherV1(input.environment,nativeRepoEntryV1)));
  const child=spawn(command,args,{cwd:input.workspace,env,stdio:["ignore","pipe","pipe"],windowsHide:true,signal:request.signal});
  if(request.level==="soft"&&child.pid!==undefined)try{setPriority(child.pid,10);}catch{}
  const note=(line:string)=>{if(input.log===undefined)return;try{appendFileSync(input.log,`${new Date((input.now??Date.now)()).toISOString()} ${line}\n`);if(statSync(input.log).size>RECLAIM_LOG_MAXIMUM_BYTES_V1)writeFileSync(input.log,readFileSync(input.log,"utf8").slice(-RECLAIM_LOG_KEEP_BYTES_V1));}catch{}};
  note(`start ${request.scope} ${request.level} pid ${child.pid??"?"}: repo ${request.arguments.join(" ")}`);
  for(const stream of[child.stdout,child.stderr])if(stream!==null)createInterface({input:stream}).on("line",line=>{note(line);request.progress(line);});
  request.spawned(child.pid??0);
  child.on("error",error=>{note("error "+error.message);reject(error);});
  child.on("close",(code,signal)=>{note(`end exit ${code} signal ${signal}`);accept({exitCode:code});});
 });
}

/** 🎚️ Reads the `diskWatermarks` of the machine budget file of a workspace (inside the repository cache root), again at most every `overrideReadMilliseconds` and only when the file's modification time moved; a missing file or key is the declared policy. */
export function createDiskWatermarkOverrideReaderV1(input:Readonly<{workspace:string;policy?:DiskWatermarkPolicyV1;now?:()=>number}>):()=>Readonly<{value?:DiskWatermarkOverrideV1;error?:string;source:"default"|"machine-file"}>{
 const policy=input.policy??DISK_WATERMARK_POLICY_V1,now=input.now??Date.now,file=join(cacheRootDirectoryV1(input.workspace,cacheLedgerV1(),"repository"),machinePolicyV1().file);
 let read:Readonly<{atMs:number;mtimeMs:number;result:Readonly<{value?:DiskWatermarkOverrideV1;error?:string;source:"default"|"machine-file"}>}>|undefined;
 return()=>{
  const at=now();
  if(read!==undefined&&at-read.atMs<policy.state.overrideReadMilliseconds)return read.result;
  let mtimeMs=0,result:Readonly<{value?:DiskWatermarkOverrideV1;error?:string;source:"default"|"machine-file"}>={source:"default"};
  try{
   mtimeMs=statSync(file).mtimeMs;
   if(read?.mtimeMs===mtimeMs){read={...read,atMs:at};return read.result;}
   const parsed=readDiskWatermarkOverrideV1(readFileSync(file,"utf8"));
   result={source:parsed.value!==undefined?"machine-file":"default",...parsed};
  }catch{}
  read={atMs:at,mtimeMs,result};return result;
 };
}

/** 📦️ The build directories outside every managed cache (native-fallback target and build directories below `unmanaged.roots`, such as `~/t/src-hub`): each child directory with its bytes by `du`, biggest first, the ones below `minimumBytes` left out; they are reported, never collected, because nothing tells which one a build still uses. The measurement walks the trees, so it runs only when the volume is below a watermark, at most every `refreshMilliseconds`, in the background, and the last answer is what a tick sees. */
export function createUnmanagedDirectoryCensusV1(input:Readonly<{home:string;policy?:DiskWatermarkPolicyV1;now?:()=>number;list?:(directory:string)=>readonly string[];size?:(path:string)=>Promise<number|undefined>}>):(wanted:boolean)=>readonly Readonly<{path:string;bytes:number}>[]{
 const policy=input.policy??DISK_WATERMARK_POLICY_V1,rules=policy.unmanaged,now=input.now??Date.now;
 const list=input.list??((directory:string)=>{try{return readdirSync(directory,{withFileTypes:true}).filter(entry=>entry.isDirectory()&&!entry.isSymbolicLink()).map(entry=>join(directory,entry.name));}catch{return[];}});
 const size=input.size??((path:string)=>new Promise<number|undefined>(done=>{const child=spawn("du",["-sk",path],{stdio:["ignore","pipe","ignore"],windowsHide:true});let out="";child.stdout.on("data",chunk=>{out+=String(chunk);});child.on("error",()=>done(undefined));child.on("close",()=>{const kilobytes=Number(out.split(/\s/u)[0]);done(Number.isFinite(kilobytes)?kilobytes*1024:undefined);});try{if(child.pid!==undefined)setPriority(child.pid,19);}catch{}}));
 let rows:readonly Readonly<{path:string;bytes:number}>[]=[],at=Number.NEGATIVE_INFINITY,running=false;
 return wanted=>{
  if(wanted&&!running&&now()-at>=rules.refreshMilliseconds){
   running=true;
   void(async()=>{
    try{
     const found:{path:string;bytes:number}[]=[];
     for(const root of rules.roots)for(const path of list(root.replaceAll("{home}",input.home))){const bytes=await size(path);if(bytes!==undefined&&bytes>=rules.minimumBytes)found.push({path,bytes});}
     rows=found.sort((first,second)=>second.bytes-first.bytes||(first.path<second.path?-1:1)).slice(0,rules.maximum);at=now();
    }catch{}finally{running=false;}
   })();
  }
  return rows;
 };
}

const ORPHAN_STATE_ROOT_POLICY_V1=orphanSchema.policy;
/** 🏭️ The controller on the real machine: the volume of the host cache store and of the workspace through the partition measurement the disk admission uses, the replacements of the machine budget file (read again at most every `overrideReadMilliseconds`, by its modification time), the lease and the state file below the warden directory, and the reclaim as a child process. */
export function createRealDiskWatermarkV1(input:Readonly<{workspace:string;wardenDirectory:string;environment?:Readonly<Record<string,string|undefined>>;platform?:string;write?:(line:string)=>void;policy?:DiskWatermarkPolicyV1;now?:()=>number}>):DiskWatermarkControllerV1{
 const environment=input.environment??process.env,policy=input.policy??DISK_WATERMARK_POLICY_V1,now=input.now??Date.now,home=casHomeOfV1(environment)??homedir();
 const root=casRootV1(environment,process.platform,home),paths=[root,input.workspace],override=createDiskWatermarkOverrideReaderV1({workspace:input.workspace,policy,now});
 const state=diskWatermarkStatePathV1(input.wardenDirectory,policy),lease=join(input.wardenDirectory,policy.state.leaseFile);
 return createDiskWatermarkV1({
  platform:input.platform??process.platform,pid:process.pid,policy,now,
  role:()=>diskWatermarkRoleV1(input.workspace),
  facts:()=>markDiskHostBoundV1(measureDiskWatermarkFactsV1(paths),policy,home),
  images:()=>measureDiskImageFactsV1(input.workspace),
  sparseImages:()=>measureSparseImageFactsV1(policy,home),
  override,
  previous:()=>{try{const value=JSON.parse(readFileSync(state,"utf8")) as unknown;return isDiskWatermarkStateV1(value)?value:undefined;}catch{return undefined;}},
  run:request=>runDiskWatermarkReclaimV1({workspace:input.workspace,environment,log:join(input.wardenDirectory,"disk-watermark.reclaim.log")},request),
  lease:()=>takeDiskWatermarkLeaseV1(lease),
  idleCollectorAlive:()=>liveIdleCollectorV1(hostCapacityDirectoryV1(environment))!==undefined,
  orphans:{intervalMilliseconds:ORPHAN_STATE_ROOT_POLICY_V1.intervalMilliseconds,sweep:async signal=>{
   const{sweepOrphanStateRootsV1,realOrphanStateRootPortsV1,orphanStateRootLineV1}=await import("../../../🧹️cache-gc/🧟️orphan-state-roots/🟦️.ts");
   const rows=await sweepOrphanStateRootsV1(realOrphanStateRootPortsV1({signal,checkout:input.workspace,home,capacity:hostCapacityDirectoryV1(environment),...environment.SEMIO_MACHINE_STATE_DIRECTORY===undefined?{}:{own:environment.SEMIO_MACHINE_STATE_DIRECTORY}}),{dryRun:false,signal});
   return rows.flatMap(row=>{const line=orphanStateRootLineV1(row,"both");return line===undefined?[]:[line];});
  }},
  unmanaged:createUnmanagedDirectoryCensusV1({home,policy,now}),
  collectable:level=>measureDiskCollectableV1(input.workspace,level,diskWatermarkRoleV1(input.workspace),policy),
  holdLease:pid=>{const self=ownProcessIdentityV1();writeFileSync(lease,JSON.stringify({pid:self.pid,startMs:self.startMs,childPid:pid}));},
  write:input.write??(line=>{process.stderr.write(line+"\n");}),
  relief:{scope:facts=>{
   const scope=diskReliefScopeV1({workspace:input.workspace,root,facts});
   return scope!==undefined&&enableDiskReliefV1(input.wardenDirectory,scope)?scope:undefined;
  },
   pending:(scope,facts,target)=>pendingDiskReliefV1(input.wardenDirectory,scope,facts,target)},
  publish:(value,scope)=>{
   const temporary=`${state}.${process.pid}.tmp`;mkdirSync(input.wardenDirectory,{recursive:true});writeFileSync(temporary,JSON.stringify(value));renameSync(temporary,state);
   publishDiskReliefAuthorityV1(input.wardenDirectory,scope===undefined||value.thresholds===undefined?undefined:
    {version:1,scope,pid:process.pid,birthMs:ownProcessIdentityV1().startMs,atMs:value.atMs,targetBytes:value.thresholds.targetBytes});
  },
 });
}
