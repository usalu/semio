import {profilePhaseV1} from "../../⏱️profile/🟨️.mjs";
import {snapshotFillHashesV1,snapshotHashEntriesPortV1} from "../🧮️digest/📁️files/🟦️.ts";
import {createHash,randomBytes} from "node:crypto";
import {appendFileSync,constants,copyFileSync,existsSync,lstatSync,mkdirSync,readFileSync,readdirSync,realpathSync,renameSync,rmSync,statSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {rm as removeSnapshotDirectory} from "node:fs/promises";
import {basename,dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {snapshotRecordDigestEntriesV1,snapshotSealedDigestV1} from "../🧮️digest/🟦️.ts";
import digestSchema from "../🧮️digest/🧬️schema/🔣️.json" with {type:"json"};
import policy from "../🔣️.json" with {type:"json"};
import {journalReadV1,type JournalCursorV1} from "../../📜️change-journal/🟦️.ts";
import {snapshotVerifyTreeV1,snapshotVerificationEntriesPortV1} from "../🩺️verification/🟦️.ts";
import {snapshotCaptureV1,snapshotCopyConvergedV1,snapshotRemoveFileV1,snapshotEffectiveLimitsV1,snapshotLimitsWithRootsV1,snapshotThawLinksV1,snapshotCopyFileV1,snapshotFingerprintV1,snapshotObservedFilesV1,snapshotExcludedV1,snapshotLinkTargetV1,snapshotReadManifestV1,snapshotRequireManifestV1,snapshotStatV1,snapshotWalkDirectoryV1,snapshotWriteAtomicV1,type ManifestV1,type SnapshotPortsV1,type SnapshotReceiptV1,type SnapshotModeV1} from "../🟦️.ts";
import {snapshotLaneNameV1,type SnapshotPolicyV1} from "../🪨️lane-store/🟦️.ts";
import {snapshotLeaseGuardV1,snapshotLeaseTakeV1} from "../🔒️lease/🟦️.ts";
import {snapshotEntryMaterializedV1,snapshotUnmaterializedEntriesV1} from "../📋️inventory/🟦️.ts";
import {snapshotFeedAskV1,type SnapshotFeedAskV1} from "../📡️feed/🟦️.ts";
import {snapshotFeedExpandV1,type SnapshotFeedDiskV1} from "../📡️feed/🧭️expand/🟦️.ts";
import {NEVER_INPUT_V1} from "../../🕸️graph/🧭️roster/🟨️.mjs";
import inventory from "../📋️inventory/🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

const rules=policy as SnapshotPolicyV1;

/** 🧱️ The persistent snapshot of a machine: one tree advanced from the replica journal, its state (generation, digest, journal cursor, moment of the last full verification) and the generation log the lane roots refresh from. */
export type SnapshotBaseStateV1=Readonly<{version:1;generation:number;digest:string;files:number;cursor:JournalCursorV1;verifiedAtMs:number;advancedAtMs?:number;feed?:string;changelogFrom:number;updating?:true;closure?:string;workspaceRoots?:readonly string[];pending?:Readonly<Record<string,Readonly<{operation:string;sha256?:string}>>>}>;
/** 📸️ What advancing the persistent snapshot did: `witnessed` says the live closure checked the journal, `witness` by what (`feed`: the change feed of the checkout named every change since the token of the last advance, the cost follows the changes; `scan`: a stat scan of the whole closure, the cost follows its size), `missed` counts the live changes it named that the journal had not. */
export type SnapshotAdvanceV1=Readonly<{generation:number;digest:string;files:number;via:"journal"|"listing";changed:number;rounds:number;consistent:boolean;moved?:readonly string[];seconds:number;lagSeconds:number;pending:number;witnessed:boolean;witness:"feed"|"scan";missed:number}>;
/** 🤝️ The shared generation: the generation a peer advanced while the caller waited for the lease is the caller's own advance when that advance began reading the journal after the caller arrived (strictly: within one millisecond the order is unknown) (every change made before the arrival was in the journal before the peer's first read, so the generation holds it, with exactly the lag of a solo advance), ended consistent (`advancedAtMs` is written only then), is not mid-update, belongs to the same closure rule and the caller names no paths of its own and did not ask for a fresh verification. Anything else returns undefined and the caller advances itself (the full walk when the journal cannot prove the cut).
 * @see ../🧪️tests/🤝️shared-generation/🟦️.ts */
export function snapshotSharedAdvanceV1(state:SnapshotBaseStateV1|undefined,arrivedMs:number,request:Readonly<{heavy:readonly string[];fresh?:boolean;named?:boolean}>,limits:SnapshotPolicyV1=rules,now:()=>number=Date.now):SnapshotAdvanceV1|undefined{
 if(state===undefined||state.updating===true||request.fresh===true||request.named===true||state.advancedAtMs===undefined||state.advancedAtMs<=arrivedMs||state.workspaceRoots===undefined||state.closure===undefined)return undefined;
 const effective=snapshotLimitsWithRootsV1(limits,state.workspaceRoots);
 if(closureKey(effective,request.heavy)!==state.closure||now()-state.verifiedAtMs>limits.incremental.fullVerifySeconds*1000)return undefined;
 return {generation:state.generation,digest:state.digest,files:state.files,via:"journal",changed:0,rounds:0,consistent:true,seconds:0,lagSeconds:0,pending:Object.keys(state.pending??{}).length,witnessed:true,witness:state.feed===undefined?"scan":"feed",missed:0};
}
/** 🎯️ Whether every path the caller names that belongs to the closure is exactly what the persistent snapshot holds (same identity as the manifest row, or absent on both sides): the files the caller just edited are then verified against the live tree, so a peer's generation that began after the caller arrived stays the caller's own and the caller does not advance the snapshot again behind the queue of the base lease.
 * @see ../🧪️tests/🤝️shared-generation/🟦️.ts */
export function snapshotNamedInSyncV1(root:string,manifest:string,named:readonly string[],heavy:readonly string[],limits:SnapshotPolicyV1=rules):boolean{
 const wanted=named.filter(path=>snapshotInClosureV1(path,heavy,limits));
 if(wanted.length===0)return true;
 let entries:ManifestV1["entries"];
 try{entries=snapshotRequireManifestV1(manifest).entries;}catch{return false;}
 return wanted.every(path=>{
  const live=snapshotStatV1(join(root,path)),known=entries[path];
  return live===undefined?known===undefined:known!==undefined&&known[0]===snapshotFingerprintV1(live);
 });
}
/** ⏳️ Whether a journal event of a peer has reached this checkout: a delete when the path is gone, a put when the live file has the event's content (an event without content is settled). A pending row lives until this holds or a newer event for the path replaces it; it never expires, because the replica delivers content arbitrarily long after the event. */
export function pendingSettledV1(root:string,path:string,row:Readonly<{operation:string;sha256?:string}>):boolean{
 if(row.operation==="delete")return snapshotStatV1(join(root,path))===undefined;
 if(row.sha256===undefined)return true;
 try{return createHash("sha256").update(readFileSync(join(root,path))).digest("hex")===row.sha256;}catch{return false;}
}

/** 🔌️ The seams of advance and refresh. */
export type SnapshotAdvancePortsV1=SnapshotPortsV1&Readonly<{nativeSourceMeasure?:(input:Readonly<{root:string;cwd:string;file:string;receipt:SnapshotReceiptV1;manifest:number}>)=>Promise<import("../../🧭️invocation/🗓️schedule/🦀️source/🟦️.ts").CargoSourceIdentityV1>;store?:string;extraPaths?:readonly string[];extraDirectories?:readonly string[];fresh?:boolean;journal?:typeof journalReadV1;feed?:SnapshotFeedAskV1;copied?:()=>void;liveRoot?:string;phase?:(name:SnapshotAdvancePhaseV1)=>void}>;
/** 🪤️ The places of an advance where a crash is simulated in tests and where the next run must recover. */
export type SnapshotAdvancePhaseV1="intent"|"backup"|"updating"|"stub"|"mutated"|"hashed"|"manifest"|"changelog"|"state";

/** 🗂️ The files of the persistent snapshot below the snapshot folder. */
export const snapshotBasePathsV1=(base:string,limits:SnapshotPolicyV1=rules)=>{const name=limits.incremental.lane;return {directory:join(base,name),manifest:join(base,name+"."+limits.storage.manifestFile),state:join(base,name+".state.json"),changelog:join(base,name+".changelog.jsonl"),backup:join(base,name+".previous."+limits.storage.manifestFile),intent:join(base,name+".intent.jsonl"),lock:join(base,name+limits.storage.lockSuffix)};};

/** 🧬️ The identity of the closure rule (roots, Rust roots, excluded segments and the never-input roster): a base saved under another rule is verified whole, so a root added to the policy reaches the lanes at the next command. */
const closureKey=(limits:SnapshotPolicyV1,heavy:readonly string[]):string=>createHash("sha256").update(JSON.stringify([digestSchema.definitions.Protocol.const.order,heavy,limits.roots,limits.rustRoots,limits.rootInputs,limits.excludedSegments,NEVER_INPUT_V1.directoryNames,NEVER_INPUT_V1.directoryPrefixes,NEVER_INPUT_V1.fileInfixes,inventory.definitions.ReplicaStagingName.pattern])).digest("hex").slice(0,16);
export const snapshotClosureKeyV1=closureKey;
const readState=(path:string):SnapshotBaseStateV1|undefined=>{try{const value=JSON.parse(readFileSync(path,"utf8")) as SnapshotBaseStateV1;return value.version===1&&typeof value.generation==="number"?value:undefined;}catch{return undefined;}};

/** 🔒️ Holds the lease of the persistent snapshot for one piece of work (the lease of a dead owner is reclaimed, a live one is waited for).
 * @see ../🔒️lease/🟦️.ts */
export async function snapshotWithBaseLockV1<T>(base:string,work:()=>Promise<T>,ports:Pick<SnapshotPortsV1,"sleep"|"now"|"signal"|"wait">&Readonly<{alive?:(pid:number)=>boolean}>={},limits:SnapshotPolicyV1=rules):Promise<T>{
 const sleep=ports.sleep??(milliseconds=>new Promise<void>(done=>setTimeout(done,milliseconds))),now=ports.now??Date.now,arrived=now(),limit=arrived+limits.incremental.lockWaitSeconds*1000,poll=limits.incremental.queuePollMilliseconds;
 let reportedAt=arrived;
 ports.signal?.throwIfAborted();
 const queue=join(base,limits.incremental.lane+limits.incremental.queueSuffix),ticket=join(queue,String(now()).padStart(16,"0")+"-"+process.pid+"-"+randomBytes(3).toString("hex"));
 mkdirSync(queue,{recursive:true});writeFileSync(ticket,"");
 try{
  for(;;){
   ports.signal?.throwIfAborted();
   if(snapshotQueueHeadV1(queue,ticket,now(),limits,ports.alive)){
    const release=await snapshotLeaseTakeV1(base,limits.incremental.lane,limits.storage.lockSuffix,process.pid,false);
    if(release!==undefined){
     rmSync(ticket,{force:true});
     try{return await work();}finally{release();}
    }
   }
   if(now()>limit)throw Error("snapshot-base-lock-busy");
   if(ports.wait!==undefined&&now()-reportedAt>=limits.capture.waitReportSeconds*1000){reportedAt=now();let position=1;try{position=Math.max(1,readdirSync(queue).sort().indexOf(basename(ticket))+1);}catch{}ports.wait({reason:"base-queue",seconds:Math.round((reportedAt-arrived)/1000),count:position});}
   try{const at=new Date(now());utimesSync(ticket,at,at);}catch{}
   await sleep(poll);
  }
 }finally{rmSync(ticket,{force:true});}
}

/** 📖️ Registers a reader of the persistent snapshot: a command that copies its lane from the base without holding the base lease. Readers run in parallel; an advance (the writer, which holds the lease) first waits until every live reader ended, and no reader can start meanwhile because registering takes the lease. The registration of an ended process, or older than `incremental.readerMaximumSeconds`, is void. Returns the release.
 * @see ../🧪️tests/🟦️.ts the laws */
export function snapshotBaseReaderEnterV1(base:string,limits:SnapshotPolicyV1=rules):()=>void{
 const directory=join(base,limits.incremental.lane+".readers");mkdirSync(directory,{recursive:true});
 const file=join(directory,process.pid+"-"+randomBytes(4).toString("hex"));writeFileSync(file,"");
 return ()=>rmSync(file,{force:true});
}
/** 📖️ The live readers of the persistent snapshot (void registrations are removed). */
export function snapshotBaseReadersV1(base:string,nowMs:number,limits:SnapshotPolicyV1=rules,alive:(pid:number)=>boolean=pid=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}}):number{
 const directory=join(base,limits.incremental.lane+".readers");let names:string[];
 try{names=readdirSync(directory);}catch{return 0;}
 let live=0;
 for(const name of names){
  const file=join(directory,name),pid=Number(name.split("-")[0]);let at:number;
  try{at=statSync(file).mtimeMs;}catch{continue;}
  if(Number.isInteger(pid)&&alive(pid)&&nowMs-at<limits.incremental.readerMaximumSeconds*1000)live++;else rmSync(file,{force:true});
 }
 return live;
}
/** 📖️ Before the persistent snapshot is changed: waits, bounded by `incremental.lockWaitSeconds`, until every command that still copies its lane from it ended (the caller holds the lease, so no new reader starts); reports the typed reason `base-readers`. An advance that finds the generation already advanced by a peer, or changes nothing, never calls this. */
export async function snapshotBaseReadersDrainV1(base:string,ports:Pick<SnapshotPortsV1,"sleep"|"now"|"signal"|"wait">&Readonly<{alive?:(pid:number)=>boolean}>={},limits:SnapshotPolicyV1=rules):Promise<void>{
 const sleep=ports.sleep??(milliseconds=>new Promise<void>(done=>setTimeout(done,milliseconds))),now=ports.now??Date.now,arrived=now(),limit=arrived+limits.incremental.lockWaitSeconds*1000,poll=limits.incremental.queuePollMilliseconds;
 let reportedAt=arrived,count=snapshotBaseReadersV1(base,arrived,limits,ports.alive);
 while(count>0){
  ports.signal?.throwIfAborted();
  if(now()>limit)throw Error("snapshot-base-lock-busy");
  if(ports.wait!==undefined&&now()-reportedAt>=limits.capture.waitReportSeconds*1000){reportedAt=now();ports.wait({reason:"base-readers",seconds:Math.round((reportedAt-arrived)/1000),count});}
  await sleep(poll);
  count=snapshotBaseReadersV1(base,now(),limits,ports.alive);
 }
}

/** 🎟️ Whether `ticket` is the oldest live ticket of the waiting queue of the persistent snapshot: tickets are named by arrival time, then pid; a ticket is live while its owner process exists and it was touched within `queueStaleSeconds` (a waiter touches it on every poll), so a crashed waiter never blocks the ones behind it and a waiter that arrived first is served first, whoever polls next. A queue that cannot be read admits the caller, since the lease alone is still correct.
 * @see ../🧪️tests/🎟️queue/🟦️.ts */
export function snapshotQueueHeadV1(queue:string,ticket:string,nowMs:number,limits:SnapshotPolicyV1=rules,alive:(pid:number)=>boolean=pid=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}}):boolean{
 let names:string[];
 try{names=readdirSync(queue).sort();}catch{return true;}
 for(const name of names){
  const path=join(queue,name);
  if(path===ticket)return true;
  const pid=Number(name.split("-")[1]);
  let touched:number;
  try{touched=statSync(path).mtimeMs;}catch{continue;}
  if(Number.isInteger(pid)&&alive(pid)&&nowMs-touched<limits.incremental.queueStaleSeconds*1000)return false;
  rmSync(path,{force:true});
 }
 return true;
}

/** 🎯️ Whether a journal path belongs to the closure the snapshot copies (the same rule as the listing). */
export function snapshotInClosureV1(path:string,heavyMembers:readonly string[],limits:SnapshotPolicyV1=rules):boolean{
 const parts=path.split("/");
 if(limits.rootInputs.includes(path))return true;
 if(parts.slice(0,-1).some(part=>snapshotExcludedV1(part,true,limits))||snapshotExcludedV1(parts[parts.length-1]!,false,limits))return false;
 if(parts.length===1)return true;
 if(limits.roots.includes(parts[0]!))return true;
 return limits.rustRoots.includes(parts[0]!)&&parts.length>2&&!heavyMembers.includes(parts[1]!)||limits.rustRoots.includes(parts[0]!)&&parts.length===2;
}

/** 📎️ The paths a command line names (an argument that is a file below the checkout, relative to the checkout or to the working directory): the files the caller just edited and wants checked, verified against the live tree whatever the journal says. */
export function snapshotArgumentPathsV1(root:string,cwd:string,args:readonly string[]):readonly string[]{
 const found=new Set<string>(),physical=snapshotPhysicalPathV1(root);
 if(physical===undefined)return [];
 for(const argument of args){
  if(argument===""||argument.startsWith("-"))continue;
  for(const candidate of [resolve(cwd,argument),resolve(root,argument)]){
   const inside=relative(root,candidate);
   if(inside===""||inside.startsWith("..")||isAbsolute(inside))continue;
   if(snapshotPhysicalFileV1(physical,candidate,inside)){found.add(inside.split(sep).join("/"));break;}
  }
 }
 return [...found];
}

function snapshotPhysicalPathV1(path:string):string|undefined{
 try{return realpathSync(path);}catch{return undefined;}
}

function snapshotPhysicalFileV1(physical:string,candidate:string,inside:string):boolean{
 try{return lstatSync(candidate).isFile()&&realpathSync(candidate)===join(physical,inside);}
 catch{return false;}
}

const physicalDirectoryV1=(path:string):boolean=>{
 try{return lstatSync(path,{throwIfNoEntry:false})?.isDirectory()===true;}
 catch(error){if((error as NodeJS.ErrnoException).code==="ENOTDIR")return false;throw error;}
};

const hasAncestorV1=(path:string,has:(prefix:string)=>boolean):boolean=>{
 for(let end=path.indexOf("/");end!==-1;end=path.indexOf("/",end+1))if(has(path.slice(0,end)))return true;
 return false;
};

const cargoManifestFlag="--manifest-path";
function snapshotCargoManifestOptionV1(args:readonly string[]):Readonly<{index:number;prefix:string;file:string}>|undefined{
 const index=args.findIndex(value=>value===cargoManifestFlag||value.startsWith(cargoManifestFlag+"="));
 if(index<0)return undefined;
 const attached=args[index]!==cargoManifestFlag,prefix=attached?cargoManifestFlag+"=":"",at=attached?index:index+1,file=args[at]?.slice(prefix.length);
 return file?{index:at,prefix,file}:undefined;
}

/** 🦀️ Finds the source subtree of the selected nested Cargo manifest. */
export function snapshotCargoArgumentDirectoryV1(root:string,cwd:string,args:readonly string[]):string|undefined{
 const file=resolve(cwd,snapshotCargoManifestOptionV1(args)?.file??"Cargo.toml"),directory=relative(root,dirname(file)),physical=snapshotPhysicalPathV1(root);
 if(physical===undefined||basename(file)!=="Cargo.toml"||!directory||isAbsolute(directory)||directory.split(sep)[0]===".."||!snapshotPhysicalFileV1(physical,file,join(directory,"Cargo.toml")))return undefined;
 return directory.split(sep).join("/");
}

/** 🪞️ Rebinds an absolute Cargo manifest within the live checkout to the same physically captured file. */
export function snapshotCargoChildArgumentsV1(root:string,snapshot:string,args:readonly string[]):readonly string[]{
 const option=snapshotCargoManifestOptionV1(args);
 if(!option||!isAbsolute(option.file)||basename(option.file)!=="Cargo.toml")return args;
 const inside=relative(root,option.file);
 if(!inside||isAbsolute(inside)||inside.split(sep)[0]==="..")return args;
 const physical=snapshotPhysicalPathV1(snapshot),target=join(snapshot,inside);
 if(physical===undefined||!snapshotPhysicalFileV1(physical,target,inside))return args;
 const mapped=[...args];
 mapped[option.index]=option.prefix+target;
 return mapped;
}

const unsafeRelative=(path:unknown):boolean=>typeof path!=="string"||isAbsolute(path)||/^[A-Za-z]:|\\/u.test(path)||path.split("/").some(part=>!part||part==="."||part==="..");

/** 🧾️ The paths an interrupted advance of generation `generation` was about to touch, from its intent file: each line is written before the paths of one round are mutated, a torn last line names a round that never started, and a line of another generation or an unclean path makes the intent unusable. */
function intentPathsV1(path:string,generation:number):readonly string[]|undefined{
 let text:string;
 try{text=readFileSync(path,"utf8");}catch{return undefined;}
 const found=new Set<string>();
 for(const line of text.split("\n")){
  if(!line)continue;
  let row:{g?:unknown;paths?:unknown};
  try{row=JSON.parse(line);}catch{continue;}
  if(row.g!==generation||!Array.isArray(row.paths)||row.paths.some(unsafeRelative))return undefined;
  for(const path of row.paths as string[])found.add(path);
 }
 return [...found];
}

/** 🛟️ Resumes an advance of the persistent snapshot that was killed while it mutated the tree: the manifest backup taken before the first mutation (checked against the digest of the saved state) is put back, the paths the intent file names are forgotten and removed from the tree so the next pass copies them again from the live tree, and the generation log forgets rows of the unfinished generation. Returns the state without the update mark and the touched paths, or `undefined` when the files do not prove an exact rollback (the caller then verifies the whole closure as before). */
async function recoverBaseV1(paths:ReturnType<typeof snapshotBasePathsV1>,state:SnapshotBaseStateV1,signal?:AbortSignal):Promise<Readonly<{state:SnapshotBaseStateV1;touched:readonly string[]}>|undefined>{
 if(state.updating!==true)return undefined;
 const touched=intentPathsV1(paths.intent,state.generation);
 if(touched===undefined)return undefined;
 try{
  const previous=snapshotRequireManifestV1(paths.backup);
  if((await snapshotSealedDigestV1(paths.backup,()=>snapshotRecordDigestEntriesV1(previous.entries),signal)).digest!==state.digest)return undefined;
  for(const path of touched){delete previous.entries[path];snapshotRemoveFileV1(paths.directory,path);}
  const rows=existsSync(paths.changelog)?readFileSync(paths.changelog,"utf8").split("\n").filter(line=>{if(line==="")return false;try{return (JSON.parse(line) as {g:number}).g<=state.generation;}catch{return false;}}):[];
  snapshotWriteAtomicV1(paths.changelog,rows.length?rows.join("\n")+"\n":"");
  snapshotWriteAtomicV1(paths.manifest,JSON.stringify({version:1,open:false,entries:previous.entries}));
  const {updating:_updating,...rest}=state;
  return {state:rest,touched};
 }catch{return undefined;}
}

/** 🩺️ Resumes a full verification that was killed: the manifest it started from (kept as the backup, checked against the digest of the saved state) is put back, and the tree is verified against it file by file, so that nothing is trusted: a file the manifest does not name is removed, a file whose size, kind or execute bit differ is forgotten, and where its modification time differs too its content is hashed. What is forgotten is copied again by the verification that follows, which compares the rest with the live tree as always. `undefined` when the backup is missing or not the state's: the whole snapshot is taken again. */
async function recoverVerificationV1(paths:ReturnType<typeof snapshotBasePathsV1>,state:SnapshotBaseStateV1,signal?:AbortSignal):Promise<SnapshotBaseStateV1|undefined>{
 if(state.updating!==true)return undefined;
 try{
  const previous=snapshotRequireManifestV1(paths.backup);
  if((await snapshotSealedDigestV1(paths.backup,()=>snapshotRecordDigestEntriesV1(previous.entries),signal)).digest!==state.digest||!existsSync(paths.directory))return undefined;
  await snapshotVerifyTreeV1(paths.directory,snapshotVerificationEntriesPortV1(previous.entries),snapshotRemoveFileV1,signal);
  snapshotWriteAtomicV1(paths.manifest,JSON.stringify({version:1,open:false,entries:previous.entries}));
  const {updating:_updating,...rest}=state;
  return rest;
 }catch(error){
  if(signal?.aborted)throw error;
  return undefined;
 }
}

const appendChangelog=(paths:ReturnType<typeof snapshotBasePathsV1>,generation:number,changed:readonly string[],full:boolean,state:SnapshotBaseStateV1|undefined,limits:SnapshotPolicyV1):number=>{
 const wide=full||changed.length>limits.incremental.fullChangelogThreshold;
 appendFileSync(paths.changelog,JSON.stringify(wide?{g:generation,full:true}:{g:generation,paths:changed})+"\n");
 let from=state?.changelogFrom??generation;
 if(wide)from=generation;
 if(generation-from>=limits.incremental.changelogKeep)from=generation-limits.incremental.changelogKeep+1;
 if(from>(state?.changelogFrom??0)){
  const keep=readFileSync(paths.changelog,"utf8").split("\n").filter(line=>{if(line==="")return false;try{return (JSON.parse(line) as {g:number}).g>=from;}catch{return false;}});
  snapshotWriteAtomicV1(paths.changelog,keep.join("\n")+"\n");
 }
 return from;
};

/** ⏩️ Advances the persistent snapshot to the present: with a fleet store only the paths the replica journal names since the saved cursor (plus the paths the caller names) are looked at, copied or removed, in rounds until a read of the journal brings nothing new (the cut is then consistent with the journal); without a journal, without a base, after the declared seconds without a full check (the journal is only a shortcut: a replica daemon that stopped publishing without ending must never freeze the snapshot) or when asked (`fresh`) the whole closure is listed and verified. A change gives a new generation, a line in the generation log and a new digest; no change costs one journal read. Returns what happened; the caller holds the lock. */
export async function snapshotAdvanceV1(request:Readonly<{root:string;base:string}>,ports:SnapshotAdvancePortsV1={},declared:SnapshotPolicyV1=rules):Promise<SnapshotAdvanceV1>{
 const now=ports.now??Date.now,began=now(),root=resolve(request.root),paths=snapshotBasePathsV1(request.base,declared),heavy=ports.heavyMembers??(await import("../../🚉️land/🟦️.ts")).readLandPolicyV1().overlay.heavyMembers,read=ports.journal??journalReadV1;
 const saved=readState(paths.state),recovered=saved!==undefined&&saved.updating===true&&ports.store!==undefined?await recoverBaseV1(paths,saved,ports.signal):undefined,verify=saved!==undefined&&saved.updating===true&&ports.store!==undefined&&recovered===undefined?await recoverVerificationV1(paths,saved,ports.signal):undefined,state=verify??recovered?.state??saved,redo=recovered?.touched??[],phase=ports.phase??(()=>{});
 const heard=ports.store===undefined?undefined:await profilePhaseV1("snapshot.feed.ask",()=>(ports.feed??((where,token,signal)=>snapshotFeedAskV1(where,token,signal,declared.feed as never)))(root,state?.feed??"",ports.signal)),
  viaFeed=heard?.paths!==undefined&&state?.feed!==undefined&&ports.fresh!==true&&state.updating!==true,feed=heard===undefined?{}:{feed:heard.token};
 const stale=ports.store===undefined||state===undefined||state.updating===true||ports.fresh===true||!existsSync(paths.directory)||!viaFeed&&began-state.verifiedAtMs>declared.incremental.fullVerifySeconds*1000||!existsSync(paths.manifest),
  limits=stale||state?.workspaceRoots===undefined?snapshotEffectiveLimitsV1(root,declared):snapshotLimitsWithRootsV1(declared,state.workspaceRoots),workspaceRoots=limits.roots.filter(name=>!declared.roots.includes(name)),dueFull=stale||verify!==undefined||state?.closure!==closureKey(limits,heavy);
 let updating=false;
 const beginUpdate=()=>{
  if(updating)return;
  if(!dueFull&&recovered===undefined&&existsSync(paths.manifest)){
   const temporary=paths.backup+"."+process.pid+".tmp";
   try{copyFileSync(paths.manifest,temporary,constants.COPYFILE_FICLONE);renameSync(temporary,paths.backup);}finally{rmSync(temporary,{force:true});}
   phase("backup");
  }
  if(state)snapshotWriteAtomicV1(paths.state,JSON.stringify({...state,updating:true}));
  phase("updating");
  if(!dueFull)snapshotWriteAtomicV1(paths.manifest,JSON.stringify({version:1,open:true,entries:{}}));
  phase("stub");
  updating=true;
 };
 const settle=():void=>{rmSync(paths.intent,{force:true});rmSync(paths.backup,{force:true});};
 if(dueFull){
  if(verify===undefined){
   settle();
   if(state!==undefined&&state.updating!==true&&existsSync(paths.manifest)){
    const temporary=paths.backup+"."+process.pid+".tmp";
    try{copyFileSync(paths.manifest,temporary,constants.COPYFILE_FICLONE);renameSync(temporary,paths.backup);}finally{rmSync(temporary,{force:true});}
   }
  }else rmSync(paths.intent,{force:true});
  const start=ports.store===undefined?undefined:read(ports.store,state?.cursor),changedPaths:string[]=[];
  let full=state===undefined||state.updating===true||verify!==undefined;
  beginUpdate();
  if(state?.updating)snapshotWriteAtomicV1(paths.manifest,JSON.stringify({version:1,open:true,entries:{}}));
  const receipt=await snapshotCaptureV1({root,lane:limits.incremental.lane},{...ports,base:request.base,heavyMembers:heavy,link:async()=>{},changed:(copied,removed)=>{
   if(full)return;
   if(changedPaths.length+copied.length+removed.length>limits.incremental.fullChangelogThreshold){full=true;changedPaths.length=0;return;}
   for(const path of copied)changedPaths.push(path);
   for(const path of removed)changedPaths.push(path);
  }},limits);
  const unresolved=Object.entries(state?.pending??{}).filter(([path,row])=>!pendingSettledV1(root,path,row)),generation=(state?.generation??0)+1,from=appendChangelog(paths,generation,changedPaths,full,state,limits);
  snapshotWriteAtomicV1(paths.state,JSON.stringify({version:1,generation,digest:receipt.digest,files:receipt.files,cursor:state?.cursor??start?.cursor??{},verifiedAtMs:now(),...receipt.consistent?{advancedAtMs:began}:{},changelogFrom:from,closure:closureKey(limits,heavy),workspaceRoots,...feed,...unresolved.length?{pending:Object.fromEntries(unresolved)}:{}} satisfies SnapshotBaseStateV1));
  settle();
  return {generation,digest:receipt.digest,files:receipt.files,via:"listing",changed:receipt.copied+receipt.removed,rounds:receipt.rounds,consistent:receipt.consistent,...receipt.moved===undefined?{}:{moved:receipt.moved},seconds:Math.round((now()-began)/10)/100,lagSeconds:0,pending:unresolved.length,witnessed:true,witness:"scan",missed:0};
 }
 let missed=0,intentStarted=false,cursor=state.cursor,rounds=0,consistent=false,newest=0,relist=false,loaded:ManifestV1|undefined;
 const changed=new Set<string>(),removed=new Set<string>(),extra=new Set((ports.extraPaths??[]).filter(path=>snapshotInClosureV1(path,heavy,limits))),unstable=new Set<string>();
 const belongs=(path:string)=>snapshotInClosureV1(path,heavy,limits);
 for(const explicit of ports.extraDirectories??[]){
  if(!explicit.split("/").every(part=>part!==""&&part!=="."&&part!==".."&&!/[\\:\0]/u.test(part))||!belongs(explicit+"/Cargo.toml"))continue;
  for(const base of [root,paths.directory]){
   const physical=snapshotPhysicalPathV1(base);
   if(physical===undefined)continue;
   const selected=join(physical,explicit);
   if(snapshotPhysicalPathV1(selected)===selected)snapshotWalkDirectoryV1(physical,explicit,limits,path=>{if(belongs(path))extra.add(path);},path=>belongs(path+"/Cargo.toml"));
  }
 }
 const pending=new Map<string,{operation:string;sha256?:string}>(Object.entries(state.pending??{}));
 const manifest=():ManifestV1=>loaded??=profilePhaseV1("snapshot.base.manifest.load",()=>snapshotRequireManifestV1(paths.manifest));
 snapshotThawLinksV1(paths.directory,heavy,limits,path=>Object.hasOwn(manifest().entries,path));
 const settled=(path:string,row:{operation:string;sha256?:string}):boolean=>pendingSettledV1(root,path,row);
 const cargoRoster=(path:string):boolean=>{
  const parts=path.split("/");
  return parts.at(-1)==="Cargo.toml"&&parts.every(part=>part!==""&&part!=="."&&part!==".."&&!/[\\:\0]/u.test(part))
   &&(parts.length<3||snapshotInClosureV1(path,heavy,limits));
 };
 for(let round=1;round<=limits.incremental.maximumRounds;round++){
  ports.signal?.throwIfAborted();rounds=round;
  ports.beforeRound?.(round);
  const journal=read(ports.store!,cursor);cursor=journal.cursor;
  const batch=new Set<string>(round===1?[...extra,...pending.keys(),...redo]:unstable);
  for(const event of journal.events)if(snapshotInClosureV1(event.path,heavy,limits)||cargoRoster(event.path)){batch.add(event.path);newest=Math.max(newest,event.atMs);pending.set(event.path,{operation:event.operation,...event.sha256===undefined?{}:{sha256:event.sha256}});}
  if(round===1&&viaFeed){
   const known=manifest().entries,disk:SnapshotFeedDiskV1={kind:path=>{try{return lstatSync(join(root,path)).isDirectory()?"directory":"other";}catch{return undefined;}},list:path=>{try{return readdirSync(join(root,path),{withFileTypes:true}).map(entry=>({name:entry.name,directory:entry.isDirectory()}));}catch{return undefined;}}};
   const candidates=profilePhaseV1("snapshot.feed.expand",()=>snapshotFeedExpandV1({events:heard!.paths!,belongs:path=>belongs(path)||cargoRoster(path),known:path=>Object.hasOwn(known,path),keys:()=>Object.keys(known),disk}));
   for(const path of candidates){
    if(batch.has(path))continue;
    const seen=snapshotStatV1(join(root,path)),row=known[path];
    if(seen===undefined?row!==undefined:row?.[0]!==snapshotFingerprintV1(seen)){batch.add(path);missed++;}
   }
  }else if(round===1){
   const observed=await snapshotObservedFilesV1(root,heavy,limits,ports.signal),known=manifest().entries;
   for(const [path,seen] of observed){if(batch.has(path)||!belongs(path))continue;const row=known[path];if(row===undefined||row[0]!==(typeof seen==="string"?seen:snapshotFingerprintV1(seen))){batch.add(path);missed++;}}
   for(const path of Object.keys(known))if(!observed.has(path)&&!batch.has(path)&&belongs(path)){batch.add(path);missed++;}
  }
  if(!batch.size){consistent=unstable.size===0;break;}
  (intentStarted?appendFileSync:writeFileSync)(paths.intent,JSON.stringify({g:state.generation,paths:[...batch]})+"\n");
  intentStarted=true;
  phase("intent");
  const entries=manifest().entries;
  for(const path of batch){
   ports.signal?.throwIfAborted();
   const known=entries[path];
   if(hasAncestorV1(path,prefix=>Object.hasOwn(entries,prefix))){
    if(snapshotPhysicalPathV1(dirname(join(root,path)))===join(realpathSync(root),dirname(path)))return snapshotAdvanceV1(request,{...ports,fresh:true},declared);
    pending.delete(path);continue;
   }
   if(physicalDirectoryV1(join(root,path))){
    if(known!==undefined)return snapshotAdvanceV1(request,{...ports,fresh:true},declared);
    const inside:string[]=[];
    snapshotWalkDirectoryV1(root,path,limits,child=>{if(belongs(child)&&!batch.has(child))inside.push(child);},child=>belongs(child+"/Cargo.toml"));
    if(inside.length){appendFileSync(paths.intent,JSON.stringify({g:state.generation,paths:inside})+"\n");for(const child of inside)batch.add(child);}
    pending.delete(path);continue;
   }
   const row=pending.get(path),materialized=row!==undefined&&settled(path,row);
   if(materialized)pending.delete(path);
   if(materialized&&cargoRoster(path))relist=true;
   if(!snapshotInClosureV1(path,heavy,limits))continue;
   const live=snapshotStatV1(join(root,path));
   if(live&&known===undefined&&physicalDirectoryV1(join(paths.directory,path)))return snapshotAdvanceV1(request,{...ports,fresh:true},declared);
   if(live===undefined){unstable.delete(path);if(known!==undefined){beginUpdate();snapshotRemoveFileV1(paths.directory,path);delete entries[path];removed.add(path);changed.delete(path);}}
    else if(!known||known[0]!==snapshotFingerprintV1(live)||!snapshotEntryMaterializedV1(paths.directory,path,known)){
    beginUpdate();
    const result=snapshotCopyConvergedV1(root,paths.directory,path,limits.capture.fileRetries,ports.afterCopy);
    if(result===null){unstable.delete(path);snapshotRemoveFileV1(paths.directory,path);delete entries[path];removed.add(path);changed.delete(path);}
    else if(result===undefined){unstable.add(path);}
    else{entries[path]=[result.print,null];changed.add(path);removed.delete(path);if(result.churned)unstable.add(path);else unstable.delete(path);}
    phase("mutated");
   }else unstable.delete(path);
   ports.signal?.throwIfAborted();ports.progress?.(1);
  }
  if(round===limits.incremental.maximumRounds)consistent=false;
 }
 for(const path of unstable)pending.set(path,{operation:"retry"});
 if(unstable.size)ports.wait?.({reason:"file-churn",seconds:Math.round((now()-began)/1000),count:unstable.size,first:[...unstable][0]!});
 const touched=new Set([...changed,...removed,...redo]),total=touched.size;
 let generation=state.generation,digest=state.digest,files=state.files;
 if(total>0){
  const entries=manifest().entries;
  await snapshotFillHashesV1(paths.directory,root,snapshotHashEntriesPortV1(entries),changed,ports.signal,ports.progress,ports.environment);
  phase("hashed");
  generation=state.generation+1;
  profilePhaseV1("snapshot.base.manifest.write",()=>snapshotWriteAtomicV1(paths.manifest,JSON.stringify({version:1,open:false,entries})));
  phase("manifest");
  const sealed=await profilePhaseV1("snapshot.base.manifest.digest",()=>snapshotSealedDigestV1(paths.manifest,()=>snapshotRecordDigestEntriesV1(entries),ports.signal));
  digest=sealed.digest;files=sealed.files;
  const from=appendChangelog(paths,generation,[...touched],false,state,limits);
  phase("changelog");
  snapshotWriteAtomicV1(paths.state,JSON.stringify({version:1,generation,digest,files,cursor,verifiedAtMs:viaFeed?began:state.verifiedAtMs,...consistent?{advancedAtMs:began}:{},changelogFrom:from,closure:closureKey(limits,heavy),workspaceRoots,...feed,...pending.size?{pending:Object.fromEntries(pending)}:{}} satisfies SnapshotBaseStateV1));
  phase("state");
 }else{
  if(updating)snapshotWriteAtomicV1(paths.manifest,JSON.stringify(manifest()));
  snapshotWriteAtomicV1(paths.state,JSON.stringify({...state,cursor,...viaFeed?{verifiedAtMs:began}:{},...consistent?{advancedAtMs:began}:{},feed:heard?.token,pending:pending.size?Object.fromEntries(pending):undefined} satisfies SnapshotBaseStateV1));
 }
 settle();
 if(relist&&closureKey(snapshotEffectiveLimitsV1(root,declared),heavy)!==state.closure)return snapshotAdvanceV1(request,{...ports,fresh:true},declared);
 return {generation,digest,files,via:"journal",changed:total,rounds,consistent,...consistent?{}:{moved:[...unstable].slice(0,limits.capture.movedExamples)},seconds:Math.round((now()-began)/10)/100,lagSeconds:newest===0?0:Math.max(0,Math.round((now()-newest)/1000)),pending:pending.size,witnessed:true,witness:viaFeed?"feed":"scan",missed};
}

const cloneDirectory=async(source:string,target:string,signal?:AbortSignal):Promise<void>=>{
 const {snapshotCloneTreeV1}=await import("../🪟️copy/🟦️.ts");
 await snapshotCloneTreeV1(source,target,signal);
};

/** 🔀️ Brings the run root of a lane to a generation of the persistent snapshot: only the paths the generation log names between the lane's generation and the wanted one are cloned from the snapshot (or removed), so the cost follows the changes; a lane that is new, older than the log or spans a full verification is cloned whole in one copy-on-write directory clone. The lane root keeps its path and its files' times, so the compiler's incremental state survives, and it is not touched again until the lane is refreshed: this is the generation pin of a run. A refresh that replays the log keeps the pin of the lane (marked as not cut, so its manifest is pinned again) while it mutates: the paths it touches all belong to the replayed generations, so an interrupted refresh is repaired by the next replay instead of a whole clone; a whole clone removes the pin first. Returns what was copied and removed and whether the lane was cloned whole. */
export async function snapshotRefreshLaneV1(request:Readonly<{base:string;lane:string;generation:number}>,ports:SnapshotAdvancePortsV1={},limits:SnapshotPolicyV1=rules):Promise<Readonly<{directory:string;copied:number;removed:number;whole:boolean}>>{
 return snapshotLeaseGuardV1(request.base,snapshotLaneNameV1(request.lane),limits.storage.lockSuffix,()=>refreshLaneV1(request,ports,limits));
}

const pinLaneManifestV1=(source:string,target:string):void=>{
 const temporary=target+"."+process.pid+".tmp";
 try{copyFileSync(source,temporary,constants.COPYFILE_FICLONE);renameSync(temporary,target);}
 finally{rmSync(temporary,{force:true});}
};

/** 🧩️ Carries the paths the lane cannot restore from its persistent base. */
class SnapshotBaseCopyIncomplete extends Error{
 readonly paths: readonly string[];
 constructor(paths:readonly string[]){
  super("Source snapshot copy incomplete / Kopie der Quellmomentaufnahme unvollständig"); this.paths=paths;
 }
}

/** 🧮️ The paths a lane must copy or remove to equal the base, from the closed physical manifest the lane pinned at its last cut against the manifest of the base: a lane whose generation log is gone is reconciled by this difference instead of being deleted and cloned again, so the churn follows the changed paths and not the whole closure. Nothing when the lane holds no closed manifest or a path is not a clean relative one.
 * @see https://developer.apple.com/documentation/coreservices/file_system_events */
function laneDeltaV1(laneManifest:string,base:ManifestV1["entries"]):readonly string[]|undefined{
 const held=snapshotReadManifestV1(laneManifest).entries,known=Object.keys(held);
 if(known.length===0)return undefined;
 const same=(left:[string,string|null],right:[string,string|null]):boolean=>left[0]===right[0]&&(left[1]??null)===(right[1]??null);
 const delta=[...Object.keys(base).filter(path=>held[path]===undefined||!same(held[path]!,base[path]!)),...known.filter(path=>base[path]===undefined)];
 return delta.some(unsafeRelative)?undefined:delta;
}

async function refreshLaneV1(request:Readonly<{base:string;lane:string;generation:number}>,ports:SnapshotAdvancePortsV1,limits:SnapshotPolicyV1):Promise<Readonly<{directory:string;copied:number;removed:number;whole:boolean}>>{
 const paths=snapshotBasePathsV1(request.base,limits),directory=join(request.base,snapshotLaneNameV1(request.lane)),laneFile=join(request.base,snapshotLaneNameV1(request.lane)+".lane.json"),state=readState(paths.state);
 ports.signal?.throwIfAborted();
 if(state?.updating||state?.generation!==request.generation)throw refuseBuildV1("invalid","snapshot.exact-source-snapshot-generation-required");
 let lane:{generation:number;cutGeneration?:number;verifiedAtMs?:number;cursor?:number}|undefined;
 try{
  const pin=JSON.parse(readFileSync(laneFile,"utf8"));
  if(Number.isSafeInteger(pin?.generation)&&pin.generation>=1&&pin.generation<=state.generation)lane=pin;
 }catch{}
 let reason:import("../🟦️.ts").SnapshotCloneReasonV1|undefined=lane===undefined?"pin-invalid":!existsSync(directory)?"directory-missing":lane.generation<state.changelogFrom-1?"history-expired":undefined;
 let whole=reason!==undefined;
 const todo=new Set<string>();
 if(!whole&&lane&&lane.generation!==request.generation){
  let next=lane.generation+1;
  try{
   for(const line of readFileSync(paths.changelog,"utf8").split("\n")){
    if(!line)continue;
    const row=JSON.parse(line) as {g:number;full?:boolean;paths?:string[]};
    if(row.g<=lane.generation||row.g>request.generation)continue;
    if(row.g!==next||row.full||!Array.isArray(row.paths)){whole=true;break;}
    for(const path of row.paths){
     if(typeof path!=="string"||isAbsolute(path)||/^[A-Za-z]:|\\/u.test(path)||path.split(/[\\/]/u).some(part=>!part||part==="."||part==="..")){whole=true;break;}
     todo.add(path);
    }
    if(whole)break;
    next++;
   }
  }catch{whole=true;}
  if(next!==request.generation+1)whole=true;
  if(whole)reason="history-unusable";
 }
 const entries=profilePhaseV1("snapshot.lane.manifest",()=>snapshotRequireManifestV1(paths.manifest).entries);
 if(whole&&(reason==="history-expired"||reason==="history-unusable")&&existsSync(directory)){
  const delta=laneDeltaV1(directory+"."+limits.storage.manifestFile,entries);
  if(delta!==undefined){whole=false;reason=undefined;todo.clear();for(const path of delta)todo.add(path);}
 }
 if(!whole)for(const path of todo)if(hasAncestorV1(path,prefix=>todo.has(prefix))){whole=true;reason="overlapping-paths";break;}
 const manifest=directory+"."+limits.storage.manifestFile;
 let mutating=whole||todo.size>0;
 const unseal=():void=>{
  if(whole||lane===undefined)rmSync(laneFile,{force:true});
  else snapshotWriteAtomicV1(laneFile,JSON.stringify({generation:lane.generation,cutGeneration:0}));
 };
 if(mutating){
  unseal();
  snapshotWriteAtomicV1(manifest,JSON.stringify({version:1,open:true,entries:{}}));
 }
 let copied=0,removed=0;
 if(whole){
  ports.cloning?.(snapshotLaneNameV1(request.lane),state.files,reason!);
  await ports.admit?.(state.files,ports.signal);
  await removeSnapshotDirectory(directory,{recursive:true,force:true});
  ports.signal?.throwIfAborted();
  mkdirSync(dirname(directory),{recursive:true});
  try{
   await profilePhaseV1("snapshot.lane.clone",()=>(ports.clone??cloneDirectory)(paths.directory,directory,ports.signal));
   ports.signal?.throwIfAborted();
  }catch(error){
   await removeSnapshotDirectory(directory,{recursive:true,force:true});
   throw error;
  }
  copied=state?.files??0;
  snapshotThawLinksV1(directory,ports.heavyMembers??(await import("../../🚉️land/🟦️.ts")).readLandPolicyV1().overlay.heavyMembers,limits,path=>Object.hasOwn(entries,path));
  for(const [path,row] of Object.entries(entries)){const target=snapshotLinkTargetV1(row[1]??"",directory);if(target!==undefined){rmSync(join(directory,path),{force:true});symlinkSync(target,join(directory,path));}}
 }else for(const path of todo){
  ports.signal?.throwIfAborted();
  const source=join(paths.directory,path);
  if(!snapshotStatV1(source)){snapshotRemoveFileV1(directory,path);removed++;ports.progress?.(1);continue;}
  const result=snapshotCopyFileV1(paths.directory,directory,path,limits.capture.fileRetries);
  if(typeof result!=="string")throw refuseBuildV1("failed","snapshot.source-snapshot-copy-incomplete");
  copied++;ports.progress?.(1);
 }
 const folders=(await import("../../🚉️land/🪟️overlay/🟦️.ts")).landDependencyFoldersV1(Object.keys(entries));
 const verifiedNow=(ports.now??Date.now)(),verifiedAt=lane?.verifiedAtMs,trusted=!whole&&lane!==undefined&&lane.cutGeneration===lane.generation&&existsSync(manifest)&&Number.isSafeInteger(verifiedAt)&&verifiedNow>=verifiedAt!&&verifiedNow-verifiedAt!<limits.incremental.fullVerifySeconds*1000;
 const observed:ManifestV1["entries"]=trusted?Object.create(null):entries;
 let cursor=0;
 if(trusted){
  const keys=Object.keys(entries),count=Math.min(keys.length,limits.incremental.materializationBudget),start=Number.isSafeInteger(lane?.cursor)&&lane!.cursor!>=0&&lane!.cursor!<keys.length?lane!.cursor!:0;
  for(let offset=0;offset<count;offset++){const path=keys[(start+offset)%keys.length]!;observed[path]=entries[path]!;}
  cursor=keys.length===0?0:(start+count)%keys.length;
  for(const path of todo)if(entries[path]!==undefined)observed[path]=entries[path]!;
 }
 const incomplete=await profilePhaseV1("snapshot.lane.materialization",()=>snapshotUnmaterializedEntriesV1(directory,observed,ports.signal,ports.progress));
 if(incomplete.length){
  if(!mutating){unseal();snapshotWriteAtomicV1(manifest,JSON.stringify({version:1,open:true,entries:{}}));mutating=true;}
  const unavailable=incomplete.filter(path=>!snapshotEntryMaterializedV1(paths.directory,path,entries[path]!));
  if(unavailable.length)throw new SnapshotBaseCopyIncomplete(unavailable);
  for(const path of incomplete){
   ports.signal?.throwIfAborted();
   if(typeof snapshotCopyFileV1(paths.directory,directory,path,limits.capture.fileRetries)!=="string")throw refuseBuildV1("failed","snapshot.source-snapshot-copy-incomplete");
   copied++;ports.progress?.(1);
  }
 }
 const pinning=manifest+".pinning",pin=mutating||lane?.cutGeneration!==request.generation||!existsSync(manifest);
 try{
  if(pin)pinLaneManifestV1(paths.manifest,pinning);
  ports.copied?.();
  await (ports.link??snapshotLinkLaneV1)(ports.liveRoot??"",directory,folders);
  if(pin)renameSync(pinning,manifest);
 }finally{rmSync(pinning,{force:true});}
 snapshotWriteAtomicV1(laneFile,JSON.stringify({generation:request.generation,cutGeneration:request.generation,verifiedAtMs:trusted?verifiedAt:verifiedNow,cursor}));
 return {directory,copied,removed,whole};
}

/** 🔗️ Binds the dependencies of one lane to the live checkout unless its stamp (`snapshotLinkedSuffixV1`) still equals the facts of today, then saves the stamp of what it made; `folders` are the folders of the closure that can hold a `node_modules` link. */
export const snapshotLinkLaneV1=async(liveRoot:string,directory:string,folders?:readonly string[]):Promise<void>=>{
 if(liveRoot==="")return;
 const {landLinkWorkspaceV1,landDependenciesCurrentV1,landDependencyStampV1}=await import("../../🚉️land/🪟️overlay/🟦️.ts"),file=directory+snapshotLinkedSuffixV1;
 let saved:unknown;try{saved=JSON.parse(readFileSync(file,"utf8"));}catch{}
 const current=folders!==undefined&&landDependenciesCurrentV1(liveRoot,directory,folders,saved),trace=new Map<string,boolean>();
 await profilePhaseV1("snapshot.lane.link",()=>landLinkWorkspaceV1(liveRoot,directory,undefined,undefined,undefined,undefined,folders,{current,trace}));
 if(!current&&folders!==undefined)snapshotWriteAtomicV1(file,JSON.stringify(landDependencyStampV1(liveRoot,directory,folders,trace)));
};
/** 🧷️ The suffix of the file beside a lane that holds the stamp of its last dependency binding: a lane whose stamp equals today's facts is not bound again, which spares every command the rebuild of about five thousand links. */
export const snapshotLinkedSuffixV1=".linked.json";

/** 📌️ Pins the source of one command: advances the persistent snapshot (a fleet store makes that O(changes)), refreshes the lane root to that generation and returns the receipt (digest, generation, how it was verified, the lag of the newest change the journal showed). Without a fleet store the whole closure is captured into the lane as before. `build:false` refuses to build a missing persistent snapshot (nothing is returned), so a command that only reports a digest never pays for the first full capture. */
export async function snapshotAcquireV1(request:Readonly<{root:string;lane:string;mode:SnapshotModeV1;base:string;build:boolean}>,ports:SnapshotAdvancePortsV1={},limits:SnapshotPolicyV1=rules):Promise<SnapshotReceiptV1|undefined>{
 const now=ports.now??Date.now,began=now(),arrived=began,root=resolve(request.root);
 if(ports.store===undefined){
  return snapshotCaptureV1({root,lane:request.lane,mode:request.mode},{...ports,base:request.base},limits);
 }
 if(snapshotLaneNameV1(request.lane)===limits.incremental.lane)throw refuseBuildV1("invalid","snapshot.dedicated-source-snapshot-run-lane-required");
 const paths=snapshotBasePathsV1(request.base,limits);
 if(!request.build&&readState(paths.state)===undefined)return undefined;
 const heavy=ports.heavyMembers??(await import("../../🚉️land/🟦️.ts")).readLandPolicyV1().overlay.heavyMembers;
 const refresh=(generation:number)=>profilePhaseV1("snapshot.lane.refresh",()=>snapshotRefreshLaneV1({base:request.base,lane:request.lane,generation},{...ports,liveRoot:root,heavyMembers:heavy,copied:()=>held.leave()},limits));
 const advanceBase=(options:SnapshotAdvancePortsV1)=>profilePhaseV1("snapshot.base.advance",()=>snapshotAdvanceV1({root,base:request.base},options,limits));
 const claim=(options:SnapshotAdvancePortsV1,allowShared:boolean)=>snapshotWithBaseLockV1(request.base,async()=>{
  const shareable=allowShared?snapshotSharedAdvanceV1(readState(paths.state),arrived,{heavy,...ports.fresh===undefined?{}:{fresh:ports.fresh},named:(ports.extraDirectories?.length??0)>0},limits,now):undefined;
  const shared=shareable!==undefined&&snapshotNamedInSyncV1(root,paths.manifest,ports.extraPaths??[],heavy,limits)?shareable:undefined;
  if(shared===undefined)await snapshotBaseReadersDrainV1(request.base,ports,limits);
  const advance=shared??await advanceBase({...options,heavyMembers:heavy});
  return {advance,leave:snapshotBaseReaderEnterV1(request.base,limits)};
 },ports,limits);
 let held=await claim(ports,true);
 try{
  let advance=held.advance,lane:Awaited<ReturnType<typeof snapshotRefreshLaneV1>>;
  try{lane=await refresh(advance.generation);}
  catch(error){
   if(!(error instanceof SnapshotBaseCopyIncomplete))throw error;
   held.leave();held=await claim({...ports,fresh:false,extraPaths:[...ports.extraPaths??[],...error.paths]},false);
   advance=held.advance;lane=await refresh(advance.generation);
  }
  const receipt:SnapshotReceiptV1={version:1,digest:advance.digest,files:advance.files,copied:lane.copied,removed:lane.removed,rounds:advance.rounds,consistent:advance.consistent,...advance.moved===undefined?{}:{moved:advance.moved},seconds:Math.round((now()-began)/10)/100,liveRoot:root,snapshotRoot:lane.directory,mode:request.mode,generation:advance.generation,via:advance.via,lagSeconds:advance.lagSeconds,pending:advance.pending,witnessed:advance.witnessed,witness:advance.witness,missed:advance.missed};
  return Object.freeze(receipt);
 }finally{held.leave();}
}
