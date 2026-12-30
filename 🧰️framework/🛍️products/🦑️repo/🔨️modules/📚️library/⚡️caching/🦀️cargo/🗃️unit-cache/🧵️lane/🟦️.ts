import {createHash,randomBytes} from "node:crypto";
import {closeSync,lstatSync,mkdirSync,mkdtempSync,openSync,readFileSync,readdirSync,realpathSync,renameSync,rmSync,statSync,utimesSync,writeFileSync,writeSync} from "node:fs";
import {basename,join,relative,resolve,sep} from "node:path";
import {processAliveV1,tryClaimV1} from "../🔒️lock/🟦️.ts";
import {laneHeldByBuildV1,type LaneBusyPortsV1} from "./🛡️busy/🟦️.ts";
import {laneMessageV1} from "./💬️message/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../🔏️key/🟦️.ts";
import {activeDescendantsV1,readProcessTableSyncV1,type ProcessRowV1} from "../🧯️stall/🟦️.ts";
import {ownProcessIdentityV1,parseProcessIdentityV1} from "../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";

const policy=UNIT_CACHE_POLICY_V1,layout=policy.layout,idPattern=/^[a-z0-9]{1,12}$/u;
/** 🪪️ Who a lane belongs to: the agent session address and the agent, recorded in the lane's metadata so caches and cleanup can be attributed. */
export type LaneOwnerV1=Readonly<{session:string;agent:string}>;
/** 🪪️ Names a target namespace by its complete authored physical layout. */
export function laneTargetNamespaceV1(input:Readonly<{version:number;build:string;target:string}>):string{return input.target+"-"+createHash("sha256").update(JSON.stringify({version:input.version,build:input.build,target:input.target})).digest("hex").slice(0,8)}
/** 🗺️ The directories of one lane inside a cache root; compact on purpose so Windows paths stay short. */
export function lanePathsV1(root:string,id:string){
 if(!idPattern.test(id))throw Error("Invalid Cargo lane identifier");
 const base=join(root,layout.lanes,id);
 return Object.freeze({id,base,target:join(base,laneTargetNamespaceV1({version:layout.targetIdentityVersion,build:".",target:layout.target})),build:base,temporaries:join(base,layout.compilerTemporaries),live:join(base,layout.live),stamps:join(base,layout.stamps),metadata:join(base,layout.metadata),size:join(base,layout.size),builds:join(base,layout.builds)});
}

/** 🧹️ Hands rustc the short temporary directory of a lane for its codegen files (`-Z temps-dir`): their names carry the crate name up to three times, so below the unit directory they overran the 256 character bound that the path envelope (`📏️path-envelope`) models at this place. Every compilation of a nightly toolchain gets it, whatever flags it carries (an environment `RUSTFLAGS` replaces the repository's `-Z threads=0`, which used to be the only signal and left such a lane's codegen objects in the unit directory); a stable toolchain, a probe and a compile without `--crate-name` and `--out-dir` get nothing. The same rule serves the funded lane below the short root and the in-checkout fallback lane. */
export function compilerTemporaryArgumentsV1(directory:string,args:readonly string[],environment:Readonly<Record<string,string|undefined>>={},compiler:readonly string[]=[]):readonly string[]{
 if(!args.includes("--crate-name")||!args.includes("--out-dir"))return[];
 const unstable=args.some(argument=>argument==="-Z"||argument.startsWith("-Z"))||(environment.RUSTUP_TOOLCHAIN??"").startsWith("nightly")||environment.RUSTC_BOOTSTRAP==="1"||/(?:^|[\\/])nightly(?:-|$)/u.test(compiler[0]??"");
 if(!unstable)return[];
 mkdirSync(directory,{recursive:true});return["-Z","temps-dir="+directory];
}

/** 🗑️ The environment that sends every scratch file of a compile that carries no `-Z temps-dir` (a stable toolchain, the linker's `rustc*` directories, a killed compile's leftovers) to the lane's temporaries directory, where the temporaries collector owns and reclaims it. The three variables cover macOS and Linux (`TMPDIR`) and Windows (`TMP`, `TEMP`). */
export function compilerTemporaryEnvironmentV1(directory:string):Readonly<Record<"TMPDIR"|"TMP"|"TEMP",string>>{
 mkdirSync(directory,{recursive:true});return{TMPDIR:directory,TMP:directory,TEMP:directory};
}

/** 🔑️ The affinity key of a crate set: the same sorted, de-duplicated names always give the same key, an empty set (a whole-workspace command) gives `*`. */
export function crateKeyV1(crates:readonly string[]):string{
 const names=[...new Set(crates)].sort();return names.length===0?"*":createHash("sha256").update(JSON.stringify(names)).digest("hex").slice(0,12);
}

/** 🗺️ The key of a Cargo workspace (its manifest root): the same directory always gives the same key, whatever its spelling. Incremental state of one workspace is never warm for another, so a lane's affinity is its workspace together with its crate set. */
export function workspaceKeyV1(workspace:string):string{return createHash("sha256").update(resolve(workspace)).digest("hex").slice(0,12);}

/** 🧲️ The affinity of a lane: its workspace key and its crate key joined, so incremental state of one workspace is never warm for another; without a workspace key it is the crate key alone, without a crate key a lane has none. */
export function laneAffinityV1(workspace:string|undefined,crateKey:string|undefined):string|undefined{return crateKey===undefined?undefined:workspace===undefined||workspace===""?crateKey:workspace+"/"+crateKey;}

/** 📖️ A lane's metadata file; `workspace` is the key of the Cargo workspace and `crateKey` the affinity key of the crate set the lane's incremental state was last built for. `origin` is the digest of the physical source root the lane was born for (see `componentOriginIdentityV1`): it never changes, and a lane without one is never taken for a request with one. */
export type LaneRecordV1=Readonly<{version:1;id:string;createdMs:number;session?:string;agent?:string;workspace?:string;crateKey?:string;crates?:readonly string[];holdUntilMs?:number;usedMs?:number;flavour?:string;origin?:string}>;

/** 📚️ Reads a lane's metadata file. */
export function readLaneV1(root:string,id:string):LaneRecordV1|undefined{try{return JSON.parse(readFileSync(lanePathsV1(root,id).metadata,"utf8"));}catch{return undefined;}}

const isLaneRecordV1=(row:unknown,id:string):row is LaneRecordV1=>{const record=row as Partial<LaneRecordV1>|null;return record?.version===1&&record.id===id&&Number.isFinite(record.createdMs)&&(record.holdUntilMs===undefined||Number.isFinite(record.holdUntilMs));};
const toldUnreadableV1=new Set<string>();

/** 🩹️ Until when a lane whose metadata file cannot be read as its record counts as held: its last write plus `restartHoldMilliseconds`, as far as any recorded hold reaches. A modification time later than `nowMs` (copied with its times, or the clock was set back) is replaced by the change time, which no copy carries over. Pure. */
export function unreadableLaneHoldUntilMsV1(times:Readonly<{mtimeMs:number;ctimeMs:number}>,nowMs:number):number{return Math.floor(times.mtimeMs<=nowMs?times.mtimeMs:times.ctimeMs)+policy.pool.restartHoldMilliseconds;}

/** ⛓️ When the restart hold of a lane ends, for every reader of it: the record's `holdUntilMs`; `undefined` without a metadata file (also when a plain file lies where the lane directory belongs); for a file that cannot be read or is no record of this lane `unreadableLaneHoldUntilMsV1` (`Infinity` while it cannot even be inspected), told once per process in both languages. */
export function laneHoldUntilMsV1(root:string,id:string,nowMs:number,write:(line:string)=>void=line=>{process.stderr.write(line+"\n");}):number|undefined{
 const path=lanePathsV1(root,id).metadata,missing=(error:unknown):boolean=>["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException)?.code??"");
 try{const row:unknown=JSON.parse(readFileSync(path,"utf8"));if(isLaneRecordV1(row,id)){toldUnreadableV1.delete(path);return row.holdUntilMs;}}catch(error){if(missing(error))return undefined;}
 let until=Infinity;try{until=unreadableLaneHoldUntilMsV1(statSync(path),nowMs);}catch(error){if(missing(error))return undefined;}
 if(until>nowMs&&!toldUnreadableV1.has(path)){toldUnreadableV1.add(path);write((["en","de"] as const).map(language=>laneMessageV1("laneHoldUnreadable",{lane:id,path,until:Number.isFinite(until)?new Date(until).toISOString():"∞"},language)).join("\n"));}
 return until;
}

/** 📏️ The size last measured for a lane by the collector, with the part its Cargo incremental sessions hold; `undefined` until it was measured. */
export function readLaneSizeV1(root:string,id:string):Readonly<{bytes:number;incrementalBytes:number;measuredMs:number;temporariesBytes?:number}>|undefined{
 try{const row=JSON.parse(readFileSync(lanePathsV1(root,id).size,"utf8"));return Number.isSafeInteger(row?.bytes)&&Number.isSafeInteger(row?.incrementalBytes)&&Number.isSafeInteger(row?.measuredMs)?{bytes:row.bytes,incrementalBytes:row.incrementalBytes,measuredMs:row.measuredMs,...Number.isSafeInteger(row.temporariesBytes)?{temporariesBytes:row.temporariesBytes}:{}}:undefined;}catch{return undefined;}
}

const IMAGE_FAULTS_V1:ReadonlySet<string>=new Set(["EFAULT","EIO","ENXIO","ENODEV","ENOTCONN","ESTALE"]);
/** 🩻️ Whether an error says the image under a path failed rather than the path being wrong: a volume that lost its backing (the host ran out of space for the sparse image, the image was detached under a running process) answers `EFAULT`, `EIO`, `ENXIO`, `ENODEV`, `ENOTCONN` or `ESTALE` to every call. Pure. */
export function imageFaultV1(error:unknown):boolean{return IMAGE_FAULTS_V1.has((error as NodeJS.ErrnoException)?.code??"");}
/** 🧯️ Runs a removal inside a lane image and answers whether the image still answered: an error of `imageFaultV1` ends it quietly with `false` (the image is retired whole instead), any other error is the caller's. */
export function removeInImageV1(body:()=>void):boolean{try{body();return true;}catch(error){if(imageFaultV1(error))return false;throw error;}}
const writeAtomicV1=(path:string,text:string):void=>{
 const temporary=path+"."+randomBytes(3).toString("hex"),file=openSync(temporary,"wx");
 try{
  try{writeFileSync(file,text);}finally{closeSync(file);}
  renameSync(temporary,path);
 }catch(error){
  try{rmSync(temporary,{force:true});}catch{}
  throw error;
 }
};

/** 🧮️ Records the measured size of a lane and the part its incremental sessions hold next to its metadata (a file of its own, so a measurement never overwrites a concurrent acquisition's record). */
export function recordLaneSizeV1(root:string,id:string,bytes:number,incrementalBytes:number,nowMs:number,temporariesBytes?:number):void{try{writeAtomicV1(lanePathsV1(root,id).size,JSON.stringify({bytes,incrementalBytes,measuredMs:nowMs,...temporariesBytes===undefined?{}:{temporariesBytes}}));}catch{}const record=readLaneV1(root,id),key=laneAffinityV1(record?.workspace,record?.crateKey);if(key!==undefined){recordLanePeakV1(root,key,bytes);recordLaneSettledV1(root,key,bytes-incrementalBytes);}}

/** 📈️ The most bytes a lane of each crate set has held, by lane affinity (see `laneAffinityV1`): evidence that outlives the lanes, so a lane born after its predecessor was retired is sized for what its crate set has needed instead of a flat guess. */
export type LanePeaksV1=Readonly<Record<string,number>>;
const peaksPath=(root:string):string=>join(root,layout.peaks),settledPath=(root:string):string=>join(root,layout.settled);
const readBytesByAffinityV1=(path:string):LanePeaksV1=>{
 try{const row=JSON.parse(readFileSync(path,"utf8"));return Object.freeze(Object.fromEntries(Object.entries(row as Record<string,unknown>).filter(([key,value])=>Number.isSafeInteger(value)&&(value as number)>0&&key.length>0).map(([key,value])=>[key,value as number])));}catch{return Object.freeze({});}
};
const raiseBytesByAffinityV1=(path:string,affinity:string,bytes:number):void=>{
 try{if(!Number.isSafeInteger(bytes)||bytes<=0)return;const rows=readBytesByAffinityV1(path);if((rows[affinity]??0)>=bytes)return;writeAtomicV1(path,JSON.stringify({...rows,[affinity]:bytes}));}catch{}
};

/** 📖️ Reads the peaks of a cache root; absent or unreadable evidence is empty. */
export function readLanePeaksV1(root:string):LanePeaksV1{return readBytesByAffinityV1(peaksPath(root));}

/** ✍️ Raises the recorded peak of a crate set to `bytes` (never lowers it, a smaller observation changes nothing); best effort, a write that fails loses only the evidence. */
export function recordLanePeakV1(root:string,affinity:string,bytes:number):void{raiseBytesByAffinityV1(peaksPath(root),affinity,bytes);}

/** 🧱️ The most bytes a lane of each crate set has held without its Cargo incremental sessions (what a lane with incremental compilation switched off grows to), by lane affinity; evidence that outlives the lanes like the peaks. */
export function readLaneSettledV1(root:string):LanePeaksV1{return readBytesByAffinityV1(settledPath(root));}

/** ✍️ Raises the recorded settled size of a crate set to `bytes` (never lowers it); best effort. */
export function recordLaneSettledV1(root:string,affinity:string,bytes:number):void{raiseBytesByAffinityV1(settledPath(root),affinity,bytes);}

type LaneBuildsRowV1=Readonly<{startedMs:readonly number[];interruptedMs:readonly number[]}>;
const integersV1=(value:unknown):number[]=>Array.isArray(value)?value.filter((item:unknown)=>Number.isSafeInteger(item)&&(item as number)>=0) as number[]:[];
const newestFirstV1=(left:number,right:number):number=>right-left;
const readBuildsRowV1=(file:string):LaneBuildsRowV1=>{
 try{const row=JSON.parse(readFileSync(file,"utf8"));if(row?.version!==1)return {startedMs:[],interruptedMs:[]};const startedMs=integersV1(row.startedMs).sort(newestFirstV1).slice(0,policy.laneUnits.recordedBuilds);return {startedMs,interruptedMs:integersV1(row.interruptedMs).filter(value=>startedMs.includes(value))};}catch{return {startedMs:[],interruptedMs:[]};}
};
const writeBuildsRowV1=(file:string,row:LaneBuildsRowV1):void=>{writeAtomicV1(file,JSON.stringify({version:1,startedMs:row.startedMs,...row.interruptedMs.length===0?{}:{interruptedMs:row.interruptedMs}}));};
const interruptBuildV1=(file:string,startedMs:number|undefined):void=>{try{const row=readBuildsRowV1(file);if(startedMs===undefined||!row.startedMs.includes(startedMs)||row.interruptedMs.includes(startedMs))return;writeBuildsRowV1(file,{startedMs:row.startedMs,interruptedMs:[...row.interruptedMs,startedMs]});}catch{}};

/** 🧮️ The builds that count as evidence of which units a build used: the recorded starts without the interrupted ones, newest first. A build that did not end on its own (its process died, the host killed its pass) finished some units and never got to use the rest, so it neither proves a unit unused nor ages the units it finished. Pure, deterministic and language-agnostic.
 * @see ../🧹️gc/🪦️lane-units/🧪️tests/🐍️.py */
export function countedLaneBuildsV1(startedMs:readonly number[],interruptedMs:readonly number[]):readonly number[]{
 const skipped=new Set(interruptedMs);return Object.freeze([...startedMs].filter(value=>!skipped.has(value)).sort(newestFirstV1));
}

/** 🧾️ When the last builds of a lane that ended on their own started, newest first (`lane.builds`, schema `LaneBuilds`): evidence of which units a build since then used; interrupted builds are not counted (see `countedLaneBuildsV1`). Absent or unreadable evidence is empty. */
export function readLaneBuildsV1(root:string,id:string):readonly number[]{
 const row=readBuildsRowV1(lanePathsV1(root,id).builds);return countedLaneBuildsV1(row.startedMs,row.interruptedMs);
}

/** 🧾️ Records that a build entered the lane at `startedMs`; only the last `laneUnits.recordedBuilds` starts are kept. Never throws. */
export function recordLaneBuildV1(root:string,id:string,startedMs:number):void{
 try{const file=lanePathsV1(root,id).builds,row=readBuildsRowV1(file);writeBuildsRowV1(file,{startedMs:[startedMs,...row.startedMs].sort(newestFirstV1).slice(0,policy.laneUnits.recordedBuilds),interruptedMs:row.interruptedMs});}catch{}
}

/** 🪦️ Records that the build of the lane that started at `startedMs` did not end on its own (schema `LaneBuilds.interruptedMs`): the units it finished stay referenced until enough builds that did end have followed. Idempotent, never throws. */
export function recordLaneInterruptionV1(root:string,id:string,startedMs:number):void{try{interruptBuildV1(lanePathsV1(root,id).builds,startedMs);}catch{}}

/** 🛡️ Names the external claim that keeps a quiescing lane visible to collectors. */
export const laneRecoveryClaimNameV1=(id:string):string=>"lane-recovery-"+id;

/** 🚪️ Registers one running command in its lane and records who uses it for which crate set. The marker is kept fresh by a heartbeat and removed on release (a lane image that failed under the command keeps its marker: the release never turns the command's own result into an internal error, a dead holder frees the lane anyway); garbage collection never touches a lane with a fresh marker. */
export function enterLaneV1(root:string,id:string,owner?:LaneOwnerV1,crates?:readonly string[],flavour?:string,workspace?:string,origin?:string):Readonly<{paths:ReturnType<typeof lanePathsV1>;release():void}>{
 const paths=lanePathsV1(root,id),existing=readLaneV1(root,id);
 if(existing!==undefined&&existing.origin!==origin)throw Error("Cargo lane origin cannot change");
 for(const directory of[paths.target,paths.build,paths.live,paths.stamps])mkdirSync(directory,{recursive:true});
 const before=readLaneV1(root,id),names=crates===undefined?before?.crates:[...new Set(crates)].sort(),who=owner??(before?.session===undefined?undefined:{session:before.session,agent:before.agent!});
 const kept=flavour??before?.flavour,place=workspace===undefined?before?.workspace:workspaceKeyV1(workspace);
 writeAtomicV1(paths.metadata,JSON.stringify({version:1,id,createdMs:before?.createdMs??Date.now(),usedMs:Date.now(),...kept===undefined?{}:{flavour:kept},...who===undefined?{}:{session:who.session,agent:who.agent},...place===undefined?{}:{workspace:place},...origin===undefined?{}:{origin},...names===undefined?{}:{crateKey:crateKeyV1(names),crates:names.slice(0,policy.pool.listedCrates)}}));
 const startedMs=Date.now();recordLaneBuildV1(root,id,startedMs);
 const touch=()=>{try{const now=new Date(),record=readLaneV1(root,id);if(record!==undefined)writeAtomicV1(paths.metadata,JSON.stringify({...record,usedMs:now.getTime()}));utimesSync(paths.metadata,now,now);}catch{}};
 const marker=join(paths.live,process.pid+"-"+randomBytes(3).toString("hex")),write=()=>writeAtomicV1(marker,JSON.stringify({...ownProcessIdentityV1(),startedMs}));write();
 const beat=setInterval(()=>{try{const now=new Date();utimesSync(marker,now,now);}catch{}},policy.slot.heartbeatMilliseconds);beat.unref?.();
 let released=false;
 return Object.freeze({paths,release(){if(released)return;released=true;clearInterval(beat);removeInImageV1(()=>rmSync(marker,{force:true}));touch();}});
}

/** 🫀️ The lease rule of a lane holder, pure: a holder keeps its lane while the lane saw work within `idleMilliseconds` or a descendant of the holder (its cargo or rustc child) still runs; a holder that is alive and has neither (a wedged command, an idle server) pins nothing. The Python oracle and the Rust twin of the tests agree with it. */
export function laneHolderLeasedV1(input:Readonly<{activityAgeMs:number;activeDescendants:number}>,idleMilliseconds:number=policy.pool.holder.idleMilliseconds):boolean{return input.activityAgeMs<idleMilliseconds||input.activeDescendants>0;}

/** 🕰️ When the lane last saw work, in milliseconds: the newest of its use stamp, its holders' start and the modification times of its base, target, temporaries and the `deps` directories of the profiles below the target (compilers create files there); the heartbeat of a holder is no work. */
export function laneActivityMsV1(paths:ReturnType<typeof lanePathsV1>,startedMs:readonly number[]=[]):number{
 const stamp=(path:string):number=>{try{return Math.floor(statSync(path).mtimeMs);}catch{return 0;}},below=(path:string):string[]=>{try{return readdirSync(path,{withFileTypes:true}).filter(entry=>entry.isDirectory()).map(entry=>join(path,entry.name));}catch{return[];}};
 let used=0;try{const value=JSON.parse(readFileSync(paths.metadata,"utf8")).usedMs;if(Number.isSafeInteger(value))used=value;}catch{}
 const profiles=below(paths.target).flatMap(directory=>[directory,...below(directory)]);
 return Math.max(used,...startedMs,stamp(paths.metadata),stamp(paths.base),stamp(paths.target),stamp(paths.temporaries),...profiles.flatMap(directory=>[stamp(directory),stamp(join(directory,"deps"))]));
}

/** 🫀️ Whether the lane is leased: a marker of the lane belongs to a live process that still holds it (see {@link laneHolderLeasedV1}; the process table is read only for a lane without recent work, an unreadable table counts as running work). A holder whose event loop is busy for long (a provenance snapshot) is still a holder however old its heartbeat; a dead one frees the lane. */
export function laneLiveV1(paths:ReturnType<typeof lanePathsV1>,nowMs:number,table:()=>readonly ProcessRowV1[]=readProcessTableSyncV1):boolean{
 let names:string[];try{names=readdirSync(paths.live);}catch{return false;}
 const holders:number[]=[],starts:number[]=[];
 for(const name of names){
  try{const row=JSON.parse(readFileSync(join(paths.live,name),"utf8")),holder=parseProcessIdentityV1(row);if(holder!==undefined&&processAliveV1(holder)){holders.push(holder.pid);if(Number.isSafeInteger(row?.startedMs))starts.push(row.startedMs);continue;}interruptBuildV1(paths.builds,Number.isSafeInteger(row?.startedMs)?row.startedMs:undefined);rmSync(join(paths.live,name),{force:true});}catch{}
 }
 if(holders.length===0)return false;
 const age=nowMs-laneActivityMsV1(paths,starts);
 if(laneHolderLeasedV1({activityAgeMs:age,activeDescendants:0}))return true;
 const rows=table();
 return rows.length===0||holders.some(pid=>laneHolderLeasedV1({activityAgeMs:age,activeDescendants:activeDescendantsV1(rows,pid)}));
}

function treeBytes(path:string,limit:{files:number},skip?:string):number{
 let total=0,entries;try{entries=readdirSync(path,{withFileTypes:true});}catch{return 0;}
 for(const entry of entries){
  if(limit.files--<=0)return total;
  const child=join(path,entry.name);
  if(entry.isDirectory()){if(child!==skip)total+=treeBytes(child,limit);}else if(entry.isFile()){try{total+=statSync(child).size;}catch{}}
 }
 return total;
}

/** 📁️ The incremental-compilation directories of a lane's build directory (`<profile>/incremental` and `<triple>/<profile>/incremental`). */
export function incrementalDirectoriesV1(build:string):string[]{
 const found:string[]=[];
 const walk=(directory:string,depth:number)=>{let entries;try{entries=readdirSync(directory,{withFileTypes:true});}catch{return;}for(const entry of entries){if(!entry.isDirectory()||depth===0&&[layout.target,laneTargetNamespaceV1({version:layout.targetIdentityVersion,build:".",target:layout.target}),layout.live,layout.stamps].includes(entry.name))continue;const path=join(directory,entry.name);if(entry.name==="incremental")found.push(path);else if(depth<2)walk(path,depth+1);}};
 walk(build,0);return found;
}

/** 🛡️ Whether a lane is a retained product lane: a stable product workspace used within `retainMilliseconds` belongs to a release generation that is still open, so neither the pool nor the collector evicts it for its count or byte share (only free-space pressure may, after every other lane). */
export function laneRetainedV1(id:string,lastUsedMs:number,nowMs:number,holdUntilMs?:number):boolean{return id.startsWith(policy.pool.product.prefix)&&nowMs-lastUsedMs<policy.pool.product.retainMilliseconds||holdUntilMs!==undefined&&nowMs<holdUntilMs;}

/** 🕰️ When a lane was last used: the later of its recorded use stamp (`usedMs`, content that a restore or copy keeps) and the modification time of its metadata (heartbeat of older records), else the modification time of the lane directory, else `0`. */
export function laneUsedMsV1(root:string,id:string):number{
 const paths=lanePathsV1(root,id),stamp=(path:string):number=>{try{return Math.floor(statSync(path).mtimeMs);}catch{return 0;}};
 const record=readLaneV1(root,id);return Math.max(Number.isSafeInteger(record?.usedMs)?record!.usedMs!:0,stamp(paths.metadata),record===undefined?stamp(paths.base):0);
}

/** 🌡️ Whether a lane of a declared build flavour was used within `recentMilliseconds`: the lanes a build of that flavour needs are not shed for the pool's soft bounds, only by free-space pressure and never when the starting build requests them. */
export function laneRecentV1(flavour:string|undefined,lastUsedMs:number,nowMs:number):boolean{return flavour!==undefined&&nowMs-lastUsedMs<policy.pool.recentMilliseconds;}

/** 🏷️ The build flavour a shared compiler build directory stands for: its own directory name (one per build mode, see the compiler layout), `undefined` when the name is no flavour. Pure. */
export function laneFlavourV1(sharedBuild:string):string|undefined{const name=basename(sharedBuild);return new RegExp(policy.pool.flavourPattern,"u").test(name)?name:undefined;}

/** ⏳️ Holds a lane for the command that replaces the one using it (a pass the host killed a unit of restarts in the lane it compiled in, which keeps the Cargo fingerprints, incremental state and identity stamps of every unit the pass finished): until `restartHoldMilliseconds` have passed the lane is retained (see `laneRetainedV1`), and the next entry into the lane clears the hold. Best effort and silent for a lane without metadata. */
export function holdLaneV1(root:string,id:string,nowMs:number):boolean{
 try{
  const paths=lanePathsV1(root,id),claim=tryClaimV1(join(root,layout.locks),"lane-"+id);
  if(!claim&&!laneLiveV1(paths,nowMs))return false;
  try{
   const before=readLaneV1(root,id);if(before===undefined)return false;
   writeAtomicV1(paths.metadata,JSON.stringify({...before,holdUntilMs:Math.max(before.holdUntilMs??0,nowMs+policy.pool.restartHoldMilliseconds)}));interruptBuildV1(paths.builds,readBuildsRowV1(paths.builds).startedMs[0]);return true;
  }finally{claim?.release();}
 }catch{return false;}
}

/** 🙋️ Extends the hold of an idle lane for a live run that is about to build in it and waits for compiler image space (see `holdLanesForWaitingRunV1`): until `restartHoldMilliseconds` have passed the lane is retained, exactly as after `holdLaneV1`, but its recorded builds stay untouched because nothing interrupted them. `false` for a lane a process claims, a lane without metadata or a failed write. */
export function renewLaneHoldV1(root:string,id:string,nowMs:number):boolean{
 try{
  const claim=tryClaimV1(join(root,layout.locks),"lane-"+id);if(!claim)return false;
  try{const before=readLaneV1(root,id);if(before===undefined)return false;writeAtomicV1(lanePathsV1(root,id).metadata,JSON.stringify({...before,holdUntilMs:Math.max(before.holdUntilMs??0,nowMs+policy.pool.restartHoldMilliseconds)}));return true;}
  finally{claim.release();}
 }catch{return false;}
}

/** 🛡️ Extends only an exact unexpired idle lane and its original captured checkout. */
export function extendGuardedLaneRestartHoldV1(root:string,id:string,expected:Readonly<{workspace:string;crateKey:string;origin:string;session:string;agent:string;snapshotRoot:string;holdUntilMs:number}>,nowMs:number):number|undefined{
 try{
  if(!Number.isSafeInteger(nowMs)||!Number.isSafeInteger(expected.holdUntilMs)||nowMs>=expected.holdUntilMs)return undefined;
  const paths=lanePathsV1(root,id),claim=tryClaimV1(join(root,layout.locks),"lane-"+id);if(!claim)return undefined;
  try{
   const metadata=lstatSync(paths.metadata),markerPath=join(paths.build,"semio-snapshot-root.json"),markerInfo=lstatSync(markerPath);
   if(!metadata.isFile()||metadata.isSymbolicLink()||metadata.nlink!==1||!markerInfo.isFile()||markerInfo.isSymbolicLink()||markerInfo.nlink!==1||markerInfo.size>4096)return undefined;
   const before=readLaneV1(root,id);if(!before||before.id!==id||before.workspace!==expected.workspace||before.crateKey!==expected.crateKey||before.origin!==expected.origin||before.session!==expected.session||before.agent!==expected.agent||before.holdUntilMs!==expected.holdUntilMs||readdirSync(paths.live).length)return undefined;
   const marker=JSON.parse(readFileSync(markerPath,"utf8")),source=realpathSync(expected.snapshotRoot),facts=lstatSync(expected.snapshotRoot);
   if(marker.version!==1||marker.root!==expected.snapshotRoot||source!==expected.snapshotRoot||!facts.isDirectory()||facts.isSymbolicLink()||createHash("sha256").update(source).digest("hex")!==expected.origin)return undefined;
   const holdUntilMs=Math.max(expected.holdUntilMs,nowMs+policy.pool.restartHoldMilliseconds);writeAtomicV1(paths.metadata,JSON.stringify({...before,holdUntilMs}));return holdUntilMs;
  }finally{claim.release();}
 }catch{return undefined;}
}

/** ⏳️ Holds the pooled lane whose build directory is `buildDirectory` under `cacheRoot` (see `holdLaneV1`); `false` for any other directory, such as the default lane's or a fresh generation's. */
export function holdLaneOfBuildDirectoryV1(cacheRoot:string,buildDirectory:string,nowMs:number):boolean{
 const lanes=join(resolve(cacheRoot),layout.lanes),parts=relative(lanes,resolve(buildDirectory)).split(sep);
 return parts.length===1&&parts[0]!==""&&resolve(lanePathsV1(resolve(cacheRoot),parts[0]!).build)===resolve(buildDirectory)&&!policy.pool.reserved.includes(parts[0]!)&&holdLaneV1(resolve(cacheRoot),parts[0]!,nowMs);
}

/** 🧬️ The identifiers of the lanes that exist in a cache root. */
export function laneIdsV1(root:string):string[]{try{return readdirSync(join(root,layout.lanes)).filter(name=>idPattern.test(name)).sort();}catch{return[];}}

/** 🔭️ Measures every lane of a cache root for the garbage collector (logical bytes; reflinked files count in full, which only makes collection earlier) and records each size beside the lane of a recorded lane (a write into an orphan would refresh the directory stamp its age is read from), where the pool reads it. */
export function listLanesV1(root:string,nowMs:number):{id:string;bytes:number;incrementalBytes:number;temporariesBytes:number;lastUsedMs:number;live:boolean;retained:boolean;held?:true}[]{
 const base=join(root,layout.lanes);let ids:string[];try{ids=readdirSync(base).filter(name=>idPattern.test(name)&&!policy.pool.reserved.includes(name));}catch{return[];}
 return ids.map(id=>{const paths=lanePathsV1(root,id),limit={files:2_000_000},lastUsedMs=laneUsedMsV1(root,id);
  const{bytes,incrementalBytes,temporariesBytes}=measureLaneSizeV1(root,id),record=readLaneV1(root,id),holdUntilMs=laneHoldUntilMsV1(root,id,nowMs),held=(holdUntilMs??0)>nowMs;
  if(record!==undefined)recordLaneSizeV1(root,id,bytes,incrementalBytes,nowMs,temporariesBytes);
  return{id,bytes,incrementalBytes,temporariesBytes,lastUsedMs,live:laneLiveV1(paths,nowMs),retained:laneRetainedV1(id,lastUsedMs,nowMs,holdUntilMs)||laneRecentV1(record?.flavour,lastUsedMs,nowMs),...held?{held:true as const}:{}};});
}

/** 📏️ What a lane holds right now: its logical bytes, the part its Cargo incremental sessions hold and the part its compiler temporaries hold (counted in the bytes), measured with the bound of the collector's measurement; zeros for a lane that does not exist. */
export function measureLaneSizeV1(root:string,id:string):Readonly<{bytes:number;incrementalBytes:number;temporariesBytes:number}>{
 const paths=lanePathsV1(root,id),limit={files:2_000_000},incrementalBytes=incrementalDirectoriesV1(paths.build).reduce((sum,path)=>sum+treeBytes(path,limit),0),temporariesBytes=treeBytes(paths.temporaries,limit);
 return Object.freeze({bytes:temporariesBytes+treeBytes(paths.base,limit,paths.temporaries),incrementalBytes,temporariesBytes});
}

/** 📐️ The logical bytes a lane holds right now, measured with the same bound as the collector's measurement; `0` for a lane that does not exist. */
export function measureLaneBytesV1(root:string,id:string):number{return treeBytes(lanePathsV1(root,id).base,{files:2_000_000});}

/** 🧩️ Removes the files of a lane base; a base that is the mount point of its own image (a lane shard) keeps the directory (an image that failed answers every call with an error of `imageFaultV1`: its files are beyond removal and the image is retired whole instead), because a mount point cannot be removed while the image is mounted: its files go (the volume's own system directories stay, the system owns them) and the idle image is retired whole afterwards (`retireIdleLaneImagesV1`). */
function removeLaneTreeV1(base:string):void{
 let mounted=false;try{mounted=lstatSync(base).dev!==lstatSync(join(base,"..")).dev;}catch{}
 if(!mounted){rmSync(base,{recursive:true,force:true});return;}
 removeInImageV1(()=>{for(const name of readdirSync(base))if(!layout.volumeMetadata.includes(name))rmSync(join(base,name),{recursive:true,force:true});});
}

/** ⌛ Reports an active restart hold independently of lane liveness. */
export function laneRestartHeldV1(root:string,id:string,nowMs:number):boolean{return (laneHoldUntilMsV1(root,id,nowMs)??0)>nowMs;}

/** 🔏 Claims idle lane storage for collection and rechecks restart hold and liveness under the same claim as a lane acquirer. */
export function claimLaneCollectionV1(root:string,id:string,nowMs:number,ports?:LaneBusyPortsV1):Readonly<{release():void}>|undefined{
 const claim=tryClaimV1(join(root,layout.locks),"lane-"+id);
 if(!claim)return undefined;
 try{const paths=lanePathsV1(root,id);if(!laneLiveV1(paths,nowMs)&&!laneRestartHeldV1(root,id,nowMs)&&laneHeldByBuildV1(paths.base,ports)===undefined)return claim;}
 catch(error){claim.release();throw error;}
 claim.release();
 return undefined;
}

/** 🗑️ Removes a whole lane or its incremental directories under its collection claim. */
export function removeLaneV1(root:string,id:string,scope:"lane"|"incremental",nowMs:number,beforeRemoval?:(paths:ReturnType<typeof lanePathsV1>)=>boolean|void,ports?:LaneBusyPortsV1):boolean{
 const claim=claimLaneCollectionV1(root,id,nowMs,ports);if(!claim)return false;
 try{
  const paths=lanePathsV1(root,id);
  if(scope==="lane"&&beforeRemoval?.(paths)===false)return false;
  if(laneLiveV1(paths,Date.now())||laneRestartHeldV1(root,id,Date.now())||laneHeldByBuildV1(paths.base,ports)!==undefined)return false;
  if(scope==="lane")removeLaneTreeV1(paths.base);else for(const directory of incrementalDirectoriesV1(paths.build))rmSync(directory,{recursive:true,force:true});
  return true;
 }finally{claim.release();}
}

/** 🧺️ A compile attempt owns a private short directory until its compiler exits; the lane collector reclaims interrupted owners. */
export function compilerTemporaryOwnerV1(base:string):Readonly<{directory:string;close:()=>void}>{
 mkdirSync(base,{recursive:true});const directory=mkdtempSync(join(base,layout.compilerTemporaryAttemptPrefix)),identity=lstatSync(directory,{bigint:true});let closed=false;
 if(basename(directory).length!==layout.compilerTemporaryAttemptCharacters){rmSync(directory,{recursive:true,force:true});throw Error("Compiler temporary path length mismatch");}
 return Object.freeze({directory,close:()=>{if(closed)return;closed=true;try{const current=lstatSync(directory,{bigint:true});if(current.isDirectory()&&!current.isSymbolicLink()&&current.dev===identity.dev&&current.ino===identity.ino)rmSync(directory,{recursive:true,force:true});}catch{}}});
}

/** 🧺️ Holds one fresh attempt directory until the compiler and its children settle. */
export async function withCompilerTemporaryOwnerV1<T>(base:string,body:(directory:string)=>Promise<T>):Promise<T>{const owner=compilerTemporaryOwnerV1(base);try{return await body(owner.directory);}finally{owner.close();}}
