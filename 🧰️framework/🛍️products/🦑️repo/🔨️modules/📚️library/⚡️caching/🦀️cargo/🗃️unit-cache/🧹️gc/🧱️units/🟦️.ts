import {existsSync,lstatSync,readdirSync,readFileSync} from "node:fs";
import {basename,dirname,join,relative} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {acquireResourceLease} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {tryLockSessionV1,type IncrementalLockPortV1} from "../🌱️incremental/🟦️.ts";
import {buildHolderLiveV1} from "../🫀️holder/🟦️.ts";
import {laneRecoveryClaimNameV1,laneLiveV1,lanePathsV1,workspaceKeyV1} from "../../🧵️lane/🟦️.ts";
import {queuedDiskWorkspacesV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/💽️disk-reservations/🟦️.ts";
import {claimHeldV1} from "../../🔒️lock/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../🔏️key/🟦️.ts";
import {allocatedCargoBytesV1,type CargoGcControlV1} from "../📏️tree/🟦️.ts";

const policy=schema.definitions.Policy.const,order=(left:string,right:string)=>left<right?-1:left>right?1:0;
/** 📐️ The authored policy of the stale build unit collector.
 * @see ./🧬️schema/🔣️.json */
export const UNIT_POLICY_V1=policy;
/** 🧱️ One Cargo build unit (`build/<crate>/<hash>`): its allocated bytes, last use and whether it has a live holder (`buildHolderLiveV1`: a running compiler holds its lock, the build directory of its profile or its lane, or a launcher holds its profile's build lease). */
export type BuildUnitV1=Readonly<{path:string;crate:string;profile:string;bytes:number;lastUsedMs:number;held:boolean}>;
/** 🎫️ A profile of one build directory as the build lease names it. */
export type UnitProfileV1=Readonly<{buildDirectory:string;profileDirectory:string;profile:string}>;
/** 🔌️ Probes the exclusive build lease of a profile without waiting: `busy` while compilers hold it, else a lease this process holds until released. */
export type ProfileLeasePortV1=(profile:UnitProfileV1)=>Promise<"busy"|Readonly<{release():void}>>;

/** 🧩️ What a collection knows of the images the units live in when the partition is split (see `🧩️shard`): which image holds a unit path, the bytes each image must free to reach its free-space target (`0` below its high-water mark), the most its units may hold and whether it reached its target. Every image is kept below its own water marks, not only the sum of them. */
export type UnitImagesV1=Readonly<{of:(path:string)=>string;needBytes:(id:string)=>number;budgetBytes?:(id:string)=>number|undefined;satisfied:(id:string)=>boolean}>;

const directoriesOf=(path:string):string[]=>{try{return readdirSync(path,{withFileTypes:true}).filter(entry=>entry.isDirectory()).map(entry=>join(path,entry.name));}catch{return [];}};
const isDirectory=(path:string):boolean=>{try{return lstatSync(path).isDirectory();}catch{return false;}};
const modified=(path:string):number=>{try{return lstatSync(path).mtimeMs;}catch{return 0;}};
const usedAtMs=(directory:string):number=>{let latest=modified(directory);try{for(const name of readdirSync(directory))latest=Math.max(latest,modified(join(directory,name)));}catch{}return latest;};

/** 🕰️ The last time a build used the unit directory `path`: the newest change of the unit, its fingerprint files (Cargo touches them for every unit it plans, `-Z mtime-on-use`), its output directory or its compiler lock; never an access time, which measuring itself would renew. */
export function unitUsedMsV1(path:string):number{return Math.floor(Math.max(modified(path),usedAtMs(join(path,policy.marker)),modified(join(path,policy.outputDirectory)),modified(join(path,policy.lockName))));}

/** 🔐️ Takes, without waiting, the compiler's own build-directory lock of a profile (`policy.compilerLocks`): the lock Cargo itself holds for as long as a build compiles in the profile, whoever launched it (`repo cargo`, a native `cargo` in the default lane, a test runner), so it names every active build, also one that took no lease and entered no lane. `held` while a compiler holds it; otherwise a lock this process holds until `release`, so a build that starts meanwhile waits on it and the check that found the profile idle is the exclusion of the removal that follows (no check-then-delete window). A profile without such a file is idle.
 * @see ./🧬️schema/🔣️.json */
export function holdProfileCompilersV1(profile:Pick<UnitProfileV1,"profileDirectory">,lock:IncrementalLockPortV1=tryLockSessionV1):"held"|Readonly<{release():void}>{
 const taken:Array<Readonly<{release():void}>>=[];
 for(const name of policy.compilerLocks){
  const probe=lock(join(profile.profileDirectory,name));
  if(probe==="held"){for(const row of taken.reverse())row.release();return "held";}
  if(typeof probe==="object")taken.push(probe);
 }
 return {release:()=>{for(const row of [...taken].reverse())row.release();}};
}

/** 🏷️ What kind of target a unit directory builds: the sorted names of the dependency files of its fingerprint (`dep-lib-serde`, `dep-test-lib-x`, `dep-run-build-script-build-script-build`), empty for a unit Cargo only prepared. Two hash directories of one crate with the same kind are variants of one unit. */
export function unitKindV1(path:string):string{try{return readdirSync(join(path,policy.marker)).filter(name=>name.startsWith("dep-")).sort().join("|");}catch{return "";}}

/** 🗺️ Every profile directory of the compiler image that holds a `build` directory, with the build directory its lease is named by: the declared bases, at most `maximumProfileDepth` levels of profile and target-triple directories below each. Bounded directory reads only. */
export function unitProfilesV1(store:string):UnitProfileV1[]{
 const found=new Map<string,UnitProfileV1>();
 for(const pattern of policy.bases){
  let current=[store];
  for(const segment of pattern.split("/"))current=current.flatMap(dir=>segment==="*"?directoriesOf(dir):isDirectory(join(dir,segment))?[join(dir,segment)]:[]);
  for(const base of current){
   let level=[base];
   for(let depth=0;depth<policy.maximumProfileDepth;depth++){level=level.flatMap(directoriesOf).filter(dir=>basename(dir)!==policy.directory&&!(pattern===policy.laneBase&&depth===0&&policy.excludedLaneChildren.includes(basename(dir))));for(const dir of level)if(isDirectory(join(dir,policy.directory)))found.set(dir,{buildDirectory:base,profileDirectory:dir,profile:basename(dir)});}
  }
 }
 return [...found.values()].sort((left,right)=>order(left.profileDirectory,right.profileDirectory));
}

/** 🫀️ Whether a profile's lane has a live holder: a build that entered the lane, however long a unit has been idle: a running cargo creates the directories of every planned unit up front and writes into them when the unit's job starts, possibly hours later. Probed anew at every use, never cached. */
export type ProfileLivePortV1=(profile:UnitProfileV1)=>boolean;

function profileLaneIdV1(root:string,profile:UnitProfileV1):string|undefined{
 const [directory,id]=relative(root,profile.profileDirectory).replaceAll("\\","/").split("/");
 return directory===policy.laneBase.split("/")[1]&&id&&/^[a-z0-9]{1,12}$/u.test(id)?id:undefined;
}

/** ⏳️ The workspace keys of every command that waits in the disk ledger `capacityDirectory`: the key of its workspace and of every directory above it (a command queued in a sub folder of a checkout holds the lane of the checkout). */
export function queuedWorkspaceKeysV1(nowMs:number,capacityDirectory:string):ReadonlySet<string>{
 const keys=new Set<string>();
 for(const workspace of queuedDiskWorkspacesV1(capacityDirectory,nowMs))for(let at=workspace;;at=dirname(at)){keys.add(workspaceKeyV1(at));if(dirname(at)===at)break;}
 return keys;
}

/** 🫀️ The real port: the lane of a profile is the `u/l/<id>` directory above it; a profile outside a lane is never live. A lane is live while a build holds it or, when `capacityDirectory` is given, while a command of its workspace waits in the disk ledger, so the units a build finished survive the wait for room. */
export function profileLivePortV1(store:string,nowMs:number=Date.now(),capacityDirectory?:string):ProfileLivePortV1{
 const root=join(store,"u"),queued=capacityDirectory===undefined?undefined:queuedWorkspaceKeysV1(nowMs,capacityDirectory);
 return profile=>{
  const id=profileLaneIdV1(root,profile);
  if(id===undefined)return false;
  if(claimHeldV1(join(root,UNIT_CACHE_POLICY_V1.layout.locks),laneRecoveryClaimNameV1(id))||laneLiveV1(lanePathsV1(root,id),nowMs))return true;
  if(queued===undefined||queued.size===0)return false;
  try{return queued.has((JSON.parse(readFileSync(lanePathsV1(root,id).metadata,"utf8")) as {workspace?:string}).workspace??"");}catch{return false;}
 };
}

const turn=()=>new Promise<void>(done=>setImmediate(done));
/** 🔭️ Measures every unit below the profiles (every unit of a profile a build compiles in is held for as long as the build lives, however idle it looks: cargo prepares the directories of all planned units when it starts, reuses old ones it finds dirty without touching them and writes their fingerprints hours later; a build is known by the marker of its lane, the build lease of its profile or the compiler's own build-directory lock, `holdProfileCompilersV1`): allocated bytes, the last time anything in it changed (never an access time, which measuring itself would renew) and whether it has a live holder (`buildHolderLiveV1`): a running compiler holds its lock, compilers hold the build lease or the build-directory lock of its profile or a live build holds its lane. Without a lock backend a unit counts as held until the held grace has passed. */
export async function measureUnitsV1(profiles:readonly UnitProfileV1[],options:CargoGcControlV1&Readonly<{nowMs:number;busy:(profile:UnitProfileV1)=>boolean;live?:ProfileLivePortV1;lock?:IncrementalLockPortV1}>):Promise<BuildUnitV1[]>{
 const lock=options.lock??tryLockSessionV1,rows:BuildUnitV1[]=[];let done=0;
 for(const [index,profile] of profiles.entries()){
  const busy=options.busy(profile),live=options.live?.(profile)??false,compiling=(()=>{const taken=holdProfileCompilersV1(profile,lock);if(taken==="held")return true;taken.release();return false;})();
  for(const crate of directoriesOf(join(profile.profileDirectory,policy.directory))){
   options.signal?.throwIfAborted();
   const pending:Array<Omit<BuildUnitV1,"held">&Readonly<{lock:"held"|"free"|"missing"|"unsupported"}>>=[];
   for(const path of directoriesOf(crate)){
    if(!isDirectory(join(path,policy.marker)))continue;
    const used=unitUsedMsV1(path),probe=lock(join(path,policy.lockName));
    if(typeof probe==="object")probe.release();
    const bytes=await allocatedCargoBytesV1(path,policy.maximumEntriesPerUnit,options);
    pending.push({path,crate:basename(crate),profile:profile.profile,bytes,lastUsedMs:used,lock:typeof probe==="object"?"free":probe});
    if(++done%policy.yieldEvery===0)await turn();
   }
   for(const{lock:state,...unit}of pending)rows.push({...unit,held:buildHolderLiveV1({lane:live,lease:busy,compiler:compiling,lock:state,idleMilliseconds:options.nowMs-unit.lastUsedMs},policy.heldGraceMilliseconds)});
  }
  await options.progress?.(index+1,profiles.length,"scan",profile.profileDirectory);
 }
 return rows;
}

/** 🔎️ The lease directory of a store: the first ancestor that carries the repository's lease data, undefined when none does (every profile then counts as held). */
export function leaseDirectoryOfStoreV1(store:string):string|undefined{
 let current=store;for(let step=0;step<policy.lease.maximumAncestors;step++){const candidate=join(current,policy.lease.directoryFromStore);if(existsSync(candidate))return candidate;const parent=dirname(current);if(parent===current)return undefined;current=parent;}
 return undefined;
}

/** 🔒️ The build lease resource of a profile, exactly as Cargo builds name it. */
export function profileLeaseResourceV1(profile:UnitProfileV1):string{return JSON.stringify([policy.lease.namespace,profile.buildDirectory.replaceAll("\\","/").normalize("NFC"),profile.profile]);}

/** 👤️ The real port: a non-waiting exclusive try on the profile's build lease, so a compiler that starts meanwhile queues behind the collection; without a lease directory every profile counts as held. */
export function profileLeasePortV1(store:string,signal?:AbortSignal):ProfileLeasePortV1{
 const directory=leaseDirectoryOfStoreV1(store);
 return async profile=>{
  if(directory===undefined)return "busy";
  try{const lease=await acquireResourceLease({directory,resource:profileLeaseResourceV1(profile),mode:"exclusive",signal:signal??new AbortController().signal,timeoutMs:0});return {release:()=>lease.release()};}
  catch(error){if(/timed out/iu.test(String((error as Error).message)))return "busy";throw error;}
 };
}
