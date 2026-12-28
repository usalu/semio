import {spawn,spawnSync} from "node:child_process";
import {randomBytes} from "node:crypto";
import {existsSync,lstatSync,readFileSync,readdirSync,realpathSync,renameSync,rmSync,rmdirSync,statSync} from "node:fs";
import {rm as removeSnapshotDirectory} from "node:fs/promises";
import {basename,dirname,join,resolve,sep} from "node:path";
import {homedir} from "node:os";
import policy from "../🔣️.json" with {type:"json"};
import {MACHINE_STATE_PROTOCOL_V1,machinePathV1,machineStateUnindexedV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {preparePersistentPhysicalLockV1} from "../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {snapshotLeaseOwnerV1,snapshotLeaseSweepV1,snapshotLeaseTakeV1,withSnapshotLeaseMutationV1} from "../🔒️lease/🟦️.ts";
import {snapshotFolderHeldV1} from "../🧹️lanes/🏃️held.ts";
import {snapshotIncrementalDirectoryV1} from "../🧹️lanes/🗂️names.ts";
import {snapshotAnyReaderV1,snapshotLaneRetireBeginV1} from "../👁️lane-readers/🟦️.ts";

/** 📐️ The closed policy of the source snapshot: which commands run on it, the roots it copies, the capture bounds and where it lives.
 * @see ../🧬️schema/🔣️.json */
export type SnapshotPolicyV1=Readonly<typeof policy>;
const rules=policy as SnapshotPolicyV1;

/** 🧲️ Names the ownership backup beside a lane until its writeback settles. */
export const SNAPSHOT_OWN_BACKUP_SUFFIX_V1=".frozen";

export function snapshotLaneNameV1(lane:string):string{
 const name=lane.replace(/[^A-Za-z0-9._-]+/gu,"-").replace(/^[^A-Za-z0-9]+/u,"")||"lane";
 return name.toLowerCase().endsWith(SNAPSHOT_OWN_BACKUP_SUFFIX_V1)?name+"-lane":name;
}

/** 🗂️ The short folder that holds the snapshots of one checkout (below the root of the `repo land` overlays, so a socket path in it stays short): `<overlay base>/s`. */
export async function snapshotBaseV1(root:string,environment:NodeJS.ProcessEnv=process.env,limits:SnapshotPolicyV1=rules,home:string=homedir()):Promise<string>{
 const {landOverlayBaseV1}=await import("../../🚉️land/🏠️overlay-base/🟦️.ts"),overlay=landOverlayBaseV1(root,environment,home);
 machineStateUnindexedV1(overlay);
 return join(overlay,limits.storage.directory);
}

/** 🛸️ Keeps Spotlight out of the machine-state root (`.cache`, or the declared directory) of one checkout: the snapshot lane base is marked by `snapshotBaseV1`. */
export const snapshotMachineStateUnindexedV1=(root:string):boolean=>machineStateUnindexedV1(machinePathV1(root,".cache"));

/** 🔒️ Takes the lease of the snapshot folder of a lane for one command: the free lane of the pool (`<lane>`, `<lane>-2` ... up to the declared number of lanes) whose pin is at the newest generation wins, so the refresh replays the shortest generation log instead of cloning a cold lane whole; lanes without a pin keep their numbered order. A lane another live command holds yields the next one (`<lane>-2` ... up to the declared number of lanes, reused by later commands so each keeps its incremental state and its cheap journal refresh), the pid-named lane only when all are held. The lease belongs to the process and ends with the release (a crashed owner's lease is reclaimed by the next taker), and nothing removes or rewrites a lane while its lease is held.
 * @see ./🔒️lease/🟦️.ts */
export async function snapshotTakeLaneV1(base:string,lane:string,limits:SnapshotPolicyV1=rules,pid:number=process.pid):Promise<Readonly<{lane:string;busy:boolean;release:()=>void}>>{
 const suffix=limits.storage.lockSuffix,first=snapshotLaneNameV1(lane);
 const pinned=(name:string):number=>{try{const generation=(JSON.parse(readFileSync(join(base,name+".lane.json"),"utf8")) as {generation?:unknown}).generation;return typeof generation==="number"&&Number.isSafeInteger(generation)?generation:-1;}catch{return -1;}};
 const pool=[first,...Array.from({length:Math.max(0,limits.storage.maximumLanes-1)},(_,index)=>`${first}-${index+2}`)].map((name,index)=>({name,index,generation:pinned(name)})).sort((left,right)=>right.generation-left.generation||left.index-right.index);
 let name=first,release:Awaited<ReturnType<typeof snapshotLeaseTakeV1>>=undefined;
 for(const candidate of pool){release=await snapshotLeaseTakeV1(base,candidate.name,suffix,pid);if(release!==undefined){name=candidate.name;break;}}
 if(release===undefined){name=`${first}-${pid}`;release=await snapshotLeaseTakeV1(base,name,suffix,pid);}
 if(release===undefined)throw Error("snapshot-lane-busy: "+name);
 return {lane:name,busy:name!==first,release};
}

/** 📦️ Measures disk pressure while retiring idle snapshot lanes. */
export type SnapshotPruneOptionsV1=Readonly<{
 signal?:AbortSignal;
 mountPoints?:()=>readonly string[];
 progress?:(lane:string)=>void|Promise<void>;
 held?:(folder:string)=>boolean;
 pressure?:Readonly<{targetAvailableBytes:number;quietMs:number;availableBytes:()=>number|null}>;
 inodes?:Readonly<{targetFreeInodes:number;quietMs:number;freeInodes:()=>number|null}>;
 recent?:number;
 recentQuietMs?:number;
}>;

/** ⛰️ Detects a mount at or below a snapshot directory, including its resolved spelling. */
function snapshotHasMountV1(directory:string,mounts:readonly string[]):boolean{
 const absolute=resolve(directory);let physicalRoot=absolute;
 try{physicalRoot=realpathSync(absolute);}catch{}
 return mounts.some(mount=>[absolute,physicalRoot].some(root=>mount===root||mount.startsWith(root+sep)));
}

const snapshotRetiredPrefixV1=".retire-";
const snapshotDeleteDetachedV1=(path:string):boolean=>{try{spawn(process.execPath,["-e","require('node:fs').rmSync(process.argv[1],{recursive:true,force:true})",path],{detached:true,stdio:"ignore",windowsHide:true}).unref();return true;}catch{return false;}};
/** 🧹️ Retires a lane tree in constant time: the directory is renamed to a hidden sibling (a lane list never shows it, a new lane of the same name starts at once) and a detached process deletes it, so the command that prunes never waits for the removal of about 200,000 entries (measured: 100 s inline under load). A rename that fails, or a process that cannot start, removes the tree inline as before. */
async function snapshotRetireDirectoryV1(path:string):Promise<void>{
 if(lstatSync(path,{throwIfNoEntry:false})===undefined)return;
 const target=join(dirname(path),snapshotRetiredPrefixV1+basename(path)+"-"+process.pid+"-"+randomBytes(4).toString("hex"));
 try{renameSync(path,target);}catch{await removeSnapshotDirectory(path,{recursive:true,force:true});return;}
 if(!snapshotDeleteDetachedV1(target))await removeSnapshotDirectory(target,{recursive:true,force:true});
}
/** 🧹️ Removes idle snapshot lanes by age, surplus or measured storage pressure under their individual leases; a lane in which a running process stands (its working directory, `held`) is never removed. */
export async function snapshotPruneV1(base:string,nowMs:number,limits:SnapshotPolicyV1=rules,options:SnapshotPruneOptionsV1={}):Promise<readonly string[]>{
 options.signal?.throwIfAborted();
 const gone:string[]=[],suffix=limits.storage.lockSuffix,files=[limits.storage.manifestFile,"lane.json","receipt.json","execution.json","linked.json","imports.json",limits.storage.manifestFile+".pinning"];
 if(!lstatSync(base,{throwIfNoEntry:false})?.isDirectory())return gone;
 const names=readdirSync(base);
 for(const name of names)if(name.startsWith(snapshotRetiredPrefixV1)&&nowMs-(lstatSync(join(base,name),{throwIfNoEntry:false})?.mtimeMs??nowMs)>900_000)snapshotDeleteDetachedV1(join(base,name));
 snapshotLeaseSweepV1(base,nowMs);
 const physical=(name:string)=>lstatSync(join(base,name),{throwIfNoEntry:false});
 const touched=(name:string,modified:number)=>Math.max(0,...files.map(file=>lstatSync(join(base,name+"."+file),{throwIfNoEntry:false})?.mtimeMs??0))||modified;
 const lanes=names.filter(name=>!snapshotIncrementalDirectoryV1(name,limits.incremental)&&!name.startsWith(".")&&!name.endsWith(suffix)&&!name.toLowerCase().endsWith(SNAPSHOT_OWN_BACKUP_SUFFIX_V1)&&!name.endsWith(".json")&&physical(name)?.isDirectory());
 const held=options.held??snapshotFolderHeldV1(),rows=lanes.filter(name=>snapshotLeaseOwnerV1(base,name,suffix)===undefined&&!held(join(base,name)))
  .map(name=>({name,at:touched(name,physical(name)?.mtimeMs??nowMs)})).sort((a,b)=>a.at-b.at);
 const surplus=Math.max(0,lanes.length-limits.storage.maximumLanes),{pressure}=options,mountPoints=options.mountPoints??snapshotMountsV1;
 const newest=new Set(options.recent===undefined?[]:lanes.map(name=>({name,at:touched(name,physical(name)?.mtimeMs??nowMs)})).sort((a,b)=>b.at-a.at).slice(0,options.recent).map(row=>row.name));
 const due=(row:{name:string;at:number},index:number)=>{
  if(nowMs-row.at>limits.storage.keepHours*3600_000||index<surplus)return true;
  if(options.recent!==undefined&&!newest.has(row.name)&&nowMs-row.at>=(options.recentQuietMs??0))return true;
  const {inodes}=options;
  if(inodes&&nowMs-row.at>=inodes.quietMs){const free=inodes.freeInodes();if(free!==null&&free<inodes.targetFreeInodes)return true;}
  if(!pressure||nowMs-row.at<pressure.quietMs)return false;
  const available=pressure.availableBytes();
  return available!==null&&available<pressure.targetAvailableBytes;
 };

 for(const [index,row] of rows.entries()){
  options.signal?.throwIfAborted();
  if(!due(row,index))continue;
  const release=await snapshotLeaseTakeV1(base,row.name,suffix,process.pid,false);
  if(release===undefined)continue;
  try{
   options.signal?.throwIfAborted();
   const lane=physical(row.name);
   if(!lane?.isDirectory()||touched(row.name,lane.mtimeMs)!==row.at||!due(row,index))continue;
   if(options.progress){
    await options.progress(row.name);
    options.signal?.throwIfAborted();
    const current=physical(row.name);
    if(!current?.isDirectory()||current.dev!==lane.dev||current.ino!==lane.ino||touched(row.name,current.mtimeMs)!==row.at||!due(row,index))continue;
   }
   const folder=join(base,row.name),used=join(base,".used",row.name),mounts=mountPoints();
   options.signal?.throwIfAborted();
   if(snapshotHasMountV1(folder,mounts)||snapshotHasMountV1(used,mounts)||held(folder))continue;
   const retiring=snapshotLaneRetireBeginV1(base,row.name);
   if(retiring===undefined)continue;
   let retired=false;
   try{
    const backup=row.name+SNAPSHOT_OWN_BACKUP_SUFFIX_V1,backupFolder=join(base,backup);
    await snapshotRetireDirectoryV1(folder);
    if(!snapshotHasMountV1(backupFolder,mounts)&&snapshotLeaseOwnerV1(base,backup,suffix)===undefined&&!files.some(file=>existsSync(join(base,backup+"."+file))))await snapshotRetireDirectoryV1(backupFolder);
    await snapshotRetireDirectoryV1(used);
    for(const file of files)rmSync(join(base,row.name+"."+file),{force:true});
    gone.push(row.name);retired=true;
   }finally{if(retired)retiring.commit();else retiring.abort();}
  }finally{release();}
 }
 options.signal?.throwIfAborted();
 return gone;
}

/** ♻️ The steady-state retention of the lane base, applied whatever the free space: every idle lane beyond the `storage.recentLanes` most recently used goes once it has been quiet for `storage.idleMinutes`, besides the age and count caps of `snapshotPruneV1`. Lane clones diverge from the live tree with every edit, so without a bound the lanes of past agents grow the host volume until it is full.
 * @see snapshotPruneV1 */
export function snapshotPruneIdleV1(base:string,nowMs:number,limits:SnapshotPolicyV1=rules,options:SnapshotPruneOptionsV1={}):Promise<readonly string[]>{
 return snapshotPruneV1(base,nowMs,limits,{...options,recent:options.recent??limits.storage.recentLanes,recentQuietMs:options.recentQuietMs??limits.storage.idleMinutes*60_000});
}

/** 💽️ Whether `base` occupies the constrained backing device: it lies on that device (`same`), or on a mounted image whose backing file lies on it (`hosted`, named by the caller); nothing otherwise. An image above the unmap limit returns nothing to the host, so a `hosted` base gains only by reuse of freed blocks. */
export function snapshotBackingKindV1(base:string,backing:string,options:Readonly<{hosted?:readonly Readonly<{mount:string;backing:string}>[];device?:(path:string)=>number|undefined}>={}):"same"|"hosted"|undefined{
 const device=options.device??((path:string)=>statSync(path,{throwIfNoEntry:false})?.dev);
 if(options.device===undefined&&(!lstatSync(base,{throwIfNoEntry:false})?.isDirectory()||!statSync(backing,{throwIfNoEntry:false})?.isDirectory()))return undefined;
 const baseDevice=device(base),volumeDevice=device(backing);
 if(baseDevice===undefined||baseDevice===volumeDevice)return baseDevice===undefined?undefined:"same";
 return (options.hosted??[]).some(image=>{const mounted=device(image.mount),file=device(image.backing);return mounted!==undefined&&mounted===baseDevice&&file!==undefined&&file===volumeDevice;})?"hosted":undefined;
}

/** 💽️ Retires idle snapshot lanes (and stage overlays) only when they occupy the constrained backing device (`snapshotBackingKindV1`): on a hosted image every idle lane beyond the `recent` newest (default 3, lanes with a lease counted and never removed) goes once it has been quiet for `quietMs`, whatever its age; a lane used within `quietMs` stays even without a lease.
 * @see snapshotBackingKindV1 */
export async function snapshotPruneBackingV1(base:string,backing:string,nowMs:number,pressure:NonNullable<SnapshotPruneOptionsV1["pressure"]>,options:Pick<SnapshotPruneOptionsV1,"signal"|"progress"|"recent"|"recentQuietMs">&Readonly<{hosted?:readonly Readonly<{mount:string;backing:string}>[];device?:(path:string)=>number|undefined}>={}):Promise<readonly string[]>{
 options.signal?.throwIfAborted();
 const kind=snapshotBackingKindV1(base,backing,options);
 if(kind===undefined)return [];
 const available=pressure.availableBytes();
 if(available===null||available>=pressure.targetAvailableBytes)return [];
 const {hosted:_hosted,device:_device,...rest}=options,hosted=kind==="hosted";
 const lanes=await snapshotPruneV1(base,nowMs,rules,hosted?{...rest,recent:options.recent??3,recentQuietMs:pressure.quietMs}:{...rest,pressure});
 const stages=await snapshotPruneStagesV1(dirname(base),nowMs,{idleMs:pressure.quietMs,recent:options.recent??3,signal:options.signal,progress:options.progress});
 return [...lanes,...stages];
}

/** 🪞️ Retires idle stage overlays (`st-<lane>-<hash>` beside the lane base, written by `repo stage`) that nothing else ever retires: the overlay, its writer lock, its change-sync manifest and the `.real` folder a sync run keeps aside go when its writer lock is free (taken here for the removal, so a stage run that starts meanwhile refuses with `overlay.busy`), it was last used more than `idleMs` ago and it is not among the `recent` most recently used ones; a mounted overlay stays.
 * @see ../🚉️land/🎭️stage-run/🟦️.ts the stage overlay that is retired here */
export async function snapshotPruneStagesV1(folder:string,nowMs:number,options:Readonly<{idleMs:number;recent:number;signal?:AbortSignal;progress?:(name:string)=>void|Promise<void>;mountPoints?:()=>readonly string[]}>):Promise<readonly string[]>{
 options.signal?.throwIfAborted();
 const gone:string[]=[];let names:string[];try{names=readdirSync(folder);}catch{return gone;}
 const used=(name:string)=>Math.max(lstatSync(join(folder,name+".sync.json"),{throwIfNoEntry:false})?.mtimeMs??0,lstatSync(join(folder,name+".lock"),{throwIfNoEntry:false})?.mtimeMs??0,lstatSync(join(folder,name+".real"),{throwIfNoEntry:false})?.mtimeMs??0,lstatSync(join(folder,name),{throwIfNoEntry:false})?.mtimeMs??0);
 const stages=names.filter(name=>name.startsWith("st-")&&!name.includes(".")&&lstatSync(join(folder,name),{throwIfNoEntry:false})?.isDirectory()===true).map(name=>({name,at:used(name)})).sort((a,b)=>b.at-a.at);
 for(const row of stages.slice(options.recent)){
  options.signal?.throwIfAborted();
  if(nowMs-row.at<options.idleMs)continue;
  const overlay=join(folder,row.name),writer=preparePersistentPhysicalLockV1(overlay+".lock");
  let retired=false;
  try{
   if(!writer.tryLock("exclusive"))continue;
   writer.verify();
   if(snapshotHasMountV1(overlay,(options.mountPoints??snapshotMountsV1)())||used(row.name)!==row.at)continue;
   if(options.progress)await options.progress(row.name);
   await snapshotRetireDirectoryV1(overlay);
   rmSync(overlay+".sync.json",{force:true});rmSync(overlay+".real",{recursive:true,force:true});
   gone.push(row.name);retired=true;
  }finally{writer.close();}
  if(retired)rmSync(overlay+".lock",{force:true});
 }
 return gone;
}

/** 📇️ Retires idle snapshot lanes, oldest first and never one a live command holds (the per-lane lease), while the volume has fewer free inodes than `targetFreeInodes`; a volume without an inode table (`freeInodes` null) keeps every lane. A lane clone is a copy of the whole tree (about 180,000 inodes), so each retired lane is a large relief. @see snapshotPruneV1 */
export async function snapshotPruneInodesV1(base:string,nowMs:number,inodes:NonNullable<SnapshotPruneOptionsV1["inodes"]>,options:Pick<SnapshotPruneOptionsV1,"signal"|"progress"|"mountPoints">={}):Promise<readonly string[]>{
 options.signal?.throwIfAborted();
 const free=inodes.freeInodes();
 if(free===null||free>=inodes.targetFreeInodes)return [];
 return snapshotPruneV1(base,nowMs,rules,{...options,inodes});
}

/** 🏔️ Lists mount points so maintenance can preserve directories containing active volumes. */
export function snapshotMountsV1():readonly string[]{
 if(process.platform==="win32")return [];
 if(process.platform==="linux"){
  try{return readFileSync("/proc/self/mountinfo","utf8").split("\n").flatMap(line=>{
   const point=line.split(" ")[4];
   return point?[point.replace(/\\([0-7]{3})/gu,(_,code:string)=>String.fromCharCode(parseInt(code,8)))]:[];
  });}catch{return [];}
 }
 const run=spawnSync("mount",[],{encoding:"utf8",timeout:10000,windowsHide:true});
 return run.status===0?run.stdout.split("\n").flatMap(line=>{
  const point=/ on (.+) \([^()]*\)$/u.exec(line)?.[1];
  return point?[point]:[];
 }):[];
}

/** 🪞️ Whether a root is a scratch overlay of `repo land` (`<overlay parent>/<hash>/<lane or w-nonce>`): it is already a private copy that only the landing writes, so a command runs in it directly and never snapshots it a second time.
 * @see ../🚉️land/👷️remote-worker/🟦️.ts */
export const snapshotOverlayRootV1=(root:string):boolean=>{const parent=dirname(resolve(root));return /^[0-9a-f]{4}$/u.test(basename(parent))&&[".l","o"].includes(basename(dirname(parent)));};

function removeSnapshotBaseV1(base:string,folder:string):boolean{
 rmSync(base,{recursive:true,force:true});
 let entries:string[];try{entries=readdirSync(folder);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return true;throw error;}
 const marker=join(folder,MACHINE_STATE_PROTOCOL_V1.spotlightMarker);
 if(entries.length===1&&entries[0]===MACHINE_STATE_PROTOCOL_V1.spotlightMarker){const info=lstatSync(marker);if(info.isFile()&&info.size===0)rmSync(marker);}
 try{rmdirSync(folder);return true;}catch(error){const code=(error as NodeJS.ErrnoException).code;if(code==="ENOENT")return true;if(code==="ENOTEMPTY"||code==="EEXIST")return false;throw error;}
}

/** 🗑️ Removes the snapshot folder a retired overlay root left behind (`<overlay parent>/<hash(root)>`), unless a live command holds a lane lease there or a volume is mounted inside it. Returns false when a sibling keeps the parent present.
 * @see snapshotPruneOrphansV1 */
export async function snapshotRetireBaseV1(root:string,environment:NodeJS.ProcessEnv=process.env,limits:SnapshotPolicyV1=rules):Promise<boolean>{
 const base=await snapshotBaseV1(resolve(root),environment,limits),folder=dirname(base),suffix=limits.storage.lockSuffix;
 return withSnapshotLeaseMutationV1(base,()=>{
 if(!existsSync(folder))return true;
 let entries:string[];try{entries=readdirSync(base);}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;entries=[];}
 if(entries.some(entry=>entry.endsWith(suffix)&&snapshotLeaseOwnerV1(base,entry.slice(0,-suffix.length),suffix)!==undefined))return false;
 if(snapshotAnyReaderV1(base))return false;
 if(snapshotHasMountV1(folder,snapshotMountsV1()))return false;
 return removeSnapshotBaseV1(base,folder);
 });
}

/** 🧹️ Removes the snapshot folders of checkouts that are gone: below the overlay parent (`~/.l`), a `<hash>` folder whose snapshot lanes all name a live root that no longer exists (a retired `repo land` overlay) or that holds no lane at all, with no live lease and untouched for the grace period. Returns the removed folder names.
 * @see snapshotPruneV1 */
export async function snapshotPruneOrphansV1(parent:string,nowMs:number,limits:SnapshotPolicyV1=rules,graceMs:number=600_000):Promise<readonly string[]>{
 const gone:string[]=[],suffix=limits.storage.lockSuffix;
 let names:string[];try{names=readdirSync(parent);}catch{return gone;}
 const mounts=snapshotMountsV1();
 for(const name of names){
  if(!/^[0-9a-f]{4}$/u.test(name))continue;
  const folder=join(parent,name),base=join(folder,limits.storage.directory);
  if(snapshotHasMountV1(folder,mounts))continue;
  if(statSync(folder,{throwIfNoEntry:false})?.isDirectory()!==true)continue;
  if(nowMs-(statSync(folder).mtimeMs)<graceMs)continue;
  await withSnapshotLeaseMutationV1(base,()=>{
   let entries:string[];try{entries=readdirSync(base);}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;entries=[];}
   if(entries.some(entry=>entry.endsWith(suffix)&&snapshotLeaseOwnerV1(base,entry.slice(0,-suffix.length),suffix)!==undefined))return;
   if(snapshotAnyReaderV1(base))return;
   const roots=entries.filter(entry=>entry.endsWith(".receipt.json")).map(entry=>{try{return String((JSON.parse(readFileSync(join(base,entry),"utf8")) as {liveRoot?:string}).liveRoot??"");}catch{return "";}});
   if(roots.some(root=>root!==""&&existsSync(root)))return;
   if(entries.some(entry=>!entry.endsWith(".receipt.json")&&nowMs-(statSync(join(base,entry),{throwIfNoEntry:false})?.mtimeMs??0)<graceMs))return;
   if(removeSnapshotBaseV1(base,folder))gone.push(name);
  });
 }
 return gone;
}
