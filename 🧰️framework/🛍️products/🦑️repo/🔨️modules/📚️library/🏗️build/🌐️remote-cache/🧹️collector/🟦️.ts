import {randomUUID} from "node:crypto";
import {statSync} from "node:fs";
import {link,readdir,readFile,rename,stat,unlink,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {parseRemoteCacheActionResultV1,type RemoteCacheDigestV1} from "../🔬️action-result/🟦️.ts";
import {SLOT_GRACE_MILLISECONDS_V1,type StaleCauseV1,type StalenessModeV1} from "../../🪢️slots/🟦️.ts";
import {expandRemoteCacheReferencesV1,readRemoteCacheMetaV1,readRemoteCacheReferencesV1,removeRemoteCacheMetaV1,scanRemoteCacheMetaV1,type RemoteCacheMetaV1} from "../🏷️retention/🟦️.ts";
import {judgeStalenessV1,stalenessReportV1,type StalenessVerdictV1,type TreeDigestsV1} from "../🏷️retention/🍂️staleness/🟦️.ts";
import {RemoteCacheEndedOutputV1} from "../🔚️ended-output/🟦️.ts";
import {createCasSlicerV1} from "../../🗄️cas/⏳️slices/🟦️.ts";
import keepSchema from "./🧬️schema/🔣️.json" with {type:"json"};
import {ownProcessIdentityV1,parseProcessIdentityV1,processHolderAliveV1} from "../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";

/** 📇️ One stored value as the collector sees it: its slash-separated key below the store root (`<namespace>/<kind>/<first two characters>/<name>`), its size and when it was last used. */
export type RemoteCacheRowV1=Readonly<{key:string;size:number;accessed:number}>;

/** 🧱️ The finite bounds of one collection: total bytes, idle age (0 keeps entries until space is needed), the bytes a pending write needs, the bytes writers already reserved, the minimum age the budget funds and the most entries the store may hold (what its index may take in memory). */
export type RemoteCacheBoundsV1=Readonly<{maximumBytes:number;maximumAgeMilliseconds:number;now:number;need?:number;reserved?:number;minimumAgeMilliseconds?:number;maximumEntries?:number}>;

/** 🗑️ Why a value goes: it is an action result nobody can use any more, it is stale against the synchronized tree (or unreached) and the grace passed, it was unused longer than allowed (values that declared nothing), it is a piece of the live output of a command that ended (`ended-output`), or the store is over its bound and it is among the least valuable. */
export type RemoteCacheDropReasonV1="dangling"|"stale"|"age"|"budget"|"ended-output";

/** 🧾️ One planned removal. */
export type RemoteCacheDropV1=Readonly<{key:string;size:number;reason:RemoteCacheDropReasonV1;storedAt?:number}>;

/** 📏️ Entries and bytes of one side of a collection. */
export type RemoteCacheFillV1=Readonly<{entries:number;bytes:number}>;

/** 📋️ What one collection did or, for a plan, would do. */
export type RemoteCacheCollectionReportV1=Readonly<{version:1;dryRun:boolean;scanned:RemoteCacheFillV1;removed:RemoteCacheFillV1&Readonly<Record<RemoteCacheDropReasonV1,number>>;remaining:RemoteCacheFillV1;reclaimed:RemoteCacheFillV1;deferred:boolean;staleness?:ReturnType<typeof stalenessReportV1>}>;

/** 🔌️ Progress and cancellation of one directory walk or collection; `known` is the rows of the last walk of this process: a file it lists is not looked at again (the row is reused as it is), so a refresh pays for the names of the directories and the stat of new files only. */
export type RemoteCacheWalkHooksV1=Readonly<{concurrency?:number;signal?:AbortSignal;onProgress?:(stage:"scan"|"verify"|"remove",done:number,bytes:number)=>void;onStep?:(point:RemoteCacheStepV1)=>void;known?:Readonly<{get(key:string):Readonly<{size:number;accessed:number}>|undefined}>}>;

/** 💥️ The points of one removal at which a crash can be simulated: before the value goes, after it went and after its sidecar went. */
export type RemoteCacheStepV1="before-unlink"|"after-unlink"|"after-meta";

/** 🪢️ What retention adds to a plan: the sidecar of every value that has one (by key), the grace in milliseconds, the predicate of values an active claim protects and, in enforce mode, the staleness verdict of every value (the slot is a dedupe hint and never judges); `ended` names the pieces of ended output. */
export type RemoteCacheRetentionV1=Readonly<{metas:Readonly<{get(key:string):Readonly<{storedAt:number}>|undefined}>;graceMilliseconds:number;claimed?:(key:string)=>boolean;verdicts?:Readonly<{get(key:string):StalenessVerdictV1|undefined}>;ended?:Readonly<{has(key:string):boolean}>}>;

export const REMOTE_CACHE_COLLECTOR_LOCK_V1=".collector.lock",REMOTE_CACHE_SERVER_LOCK_V1=".server.lock";
const LOW_WATER_NUMERATOR=9,LOW_WATER_DENOMINATOR=10,CHECK_EVERY=256,STALE_LOCK_MILLISECONDS=6*3600000,MAXIMUM_ACTION_RESULT_BYTES=16*1048576;

const tierOf=(verdict:StalenessVerdictV1|undefined):number=>verdict===undefined||verdict.state==="undeclared"?1:verdict.state==="live"||verdict.state==="grace"?2:0;

/** 🧮️ Decides, as a pure function, what to remove: unusable entries first; with `retention.verdicts`, entries that are stale against the synchronized tree or unreached, that no claim protects and that were not stored within the grace; then the pieces of ended output under the same guards; then entries that are not live (undeclared ones) idle longer than the age (live entries are the synchronized state and are not aged out); then, until the fill including pending reservations is at most nine tenths of the bound less the bytes a write needs and, when more entries remain than `maximumEntries`, until at most nine tenths of that count remain, the least valuable entries (stale or unreached within the grace, then undeclared, then live; least recently used first, ties by key). Entries below the minimum age go after every other candidate (the minimum age is a target the budget funds, never a reason to refuse a write); entries stored within the grace and claimed entries are never taken. */
export function planRemoteCacheCollectionV1(rows:Iterable<RemoteCacheRowV1>,bounds:RemoteCacheBoundsV1,dangling:ReadonlySet<string>=new Set(),retention?:RemoteCacheRetentionV1):readonly RemoteCacheDropV1[]{
 const drops:RemoteCacheDropV1[]=[],kept:RemoteCacheRowV1[]=[],need=bounds.need??0,reserved=bounds.reserved??0,tier=new Map<string,number>(),guarded=new Set<string>(),below=new Set<string>();let bytes=0;
 for(const row of rows){
  const verdict=retention?.verdicts?.get(row.key),stored=retention?.metas.get(row.key)?.storedAt,claimed=retention?.claimed?.(row.key)===true,young=stored!==undefined&&retention!==undefined&&bounds.now-stored<retention.graceMilliseconds;
  if(dangling.has(row.key))drops.push({key:row.key,size:row.size,reason:"dangling"});
  else if((verdict?.state==="stale"||verdict?.state==="unreached")&&!claimed&&!young)drops.push({key:row.key,size:row.size,reason:"stale",...(stored===undefined?{}:{storedAt:stored})});
  else if(retention?.ended?.has(row.key)===true&&!claimed&&!young)drops.push({key:row.key,size:row.size,reason:"ended-output",...(stored===undefined?{}:{storedAt:stored})});
  else if(tierOf(verdict)<2&&!claimed&&bounds.maximumAgeMilliseconds>0&&bounds.now-row.accessed>bounds.maximumAgeMilliseconds)drops.push({key:row.key,size:row.size,reason:"age"});
  else{
   kept.push(row);bytes+=row.size;tier.set(row.key,tierOf(verdict));
   if(claimed||young)guarded.add(row.key);
   if(stored!==undefined&&bounds.minimumAgeMilliseconds!==undefined&&bounds.now-stored<bounds.minimumAgeMilliseconds)below.add(row.key);
  }
 }
 const overBytes=bytes+reserved>bounds.maximumBytes-need,cap=bounds.maximumEntries;let count=kept.length;
 if(overBytes||cap!==undefined&&count>cap){
  const target=overBytes?Math.floor(bounds.maximumBytes*LOW_WATER_NUMERATOR/LOW_WATER_DENOMINATOR)-need:Number.POSITIVE_INFINITY,most=cap===undefined||count<=cap?Number.POSITIVE_INFINITY:Math.floor(cap*LOW_WATER_NUMERATOR/LOW_WATER_DENOMINATOR);
  kept.sort((left,right)=>(Number(below.has(left.key))-Number(below.has(right.key)))||(tier.get(left.key)!-tier.get(right.key)!)||left.accessed-right.accessed||(left.key<right.key?-1:left.key>right.key?1:0));
  for(const row of kept){if(bytes+reserved<=target&&count<=most)break;if(guarded.has(row.key))continue;const stored=retention?.metas.get(row.key)?.storedAt;drops.push({key:row.key,size:row.size,reason:"budget",...(stored===undefined?{}:{storedAt:stored})});bytes-=row.size;count--;}
 }
 return drops;
}

/** 🧺️ One entry as the blob bound sees it: the blobs it references (hex digests, or the digest ids of one index), how valuable it is (0 stale or unreached, 1 undeclared, 2 declared and live) and whether a claim, a write in flight or the grace guards it; `graph` marks an entry of the protected graph class (kind `graph`) with its slot and the time it was stored. */
export type RemoteCacheBlobRowV1<R=string>=Readonly<{key:string;accessed:number;tier:number;refs:ArrayLike<R>&Iterable<R>;guarded:boolean;young?:boolean;value?:number;graph?:Readonly<{slot:string;storedAt:number}>}>;

/** 🛡️ The protected graph class of one blob bound plan: the bytes reserved for it, the time now and how long an entry a newer one of its slot replaced stays. */
export type RemoteCacheGraphClassV1=Readonly<{budgetBytes:number;now:number;graceMilliseconds:number}>;

/** 📐️ The outcome of a blob bound plan: the keys in removal order, the referenced bytes before and after, and the graph class it protected (entries and blob bytes, each blob once). */
export type RemoteCacheBlobPlanV1=Readonly<{before:number;after:number;keys:readonly string[];protectedKeys:readonly string[];protectedBytes:number;blocked:boolean}>;

const keep=keepSchema.definitions.Policy.const;

/** 💎️ The keep value of one entry, the order of magnitude of what holding its bytes is worth: a weight (an entry read again after it was stored, which means a machine restored its unit, outweighs one nobody read again) that halves for every `halfLifeSeconds` since the last read, divided by the bytes of the blobs it references, as the bit length of the integer quotient (integers only, so every implementation gives the same value; no read for ever and a huge entry give 0). The blob bound takes the lowest value first, the least recently read first within one value.
 * @see ./🧬️schema/🔣️.json */
export function keepValueV1(input:Readonly<{reused:boolean;idleMilliseconds:number;bytes:number}>):number{
 const halvings=Math.min(keep.maximumHalvings,Math.floor(Math.max(0,input.idleMilliseconds)/(keep.halfLifeSeconds*1000))),weight=BigInt(input.reused?keep.reusedWeight:keep.unreusedWeight),density=((weight<<BigInt(keep.scaleBits))>>BigInt(halvings))/BigInt(Math.max(1,Math.floor(input.bytes)));
 return density===0n?0:density.toString(2).length;
}

/** 🔁️ Whether an entry was read again more than `reuseSlackSeconds` after it was stored (the clock of the store and of the read differ by less). */
export const entryReusedV1=(storedAt:number,accessed:number):boolean=>accessed-storedAt>keep.reuseSlackSeconds*1000;

const byKeyOrder=(left:string,right:string)=>left<right?-1:left>right?1:0;

/** 🛡️ Splits the entries of the graph class: the newest entry of every slot is current, an older one is superseded (kept while the grace after its successor lasts, afterwards it is the first to leave); the current entries, most recently used first, are protected while their blobs (each once) fit the reserved bytes, the entry that crosses the reserve stays whole, the rest competes as declared entries do. */
function planGraphClassV1<R>(all:readonly RemoteCacheBlobRowV1<R>[],sizeOf:(hash:R)=>number,graph:RemoteCacheGraphClassV1):Readonly<{protectedKeys:ReadonlySet<string>;due:ReadonlySet<string>;bytes:number}>{
 const rows=all.filter(row=>row.graph!==undefined&&row.refs.length>0),newest=new Map<string,RemoteCacheBlobRowV1<R>>();
 for(const row of rows){const held=newest.get(row.graph!.slot);if(held===undefined||row.graph!.storedAt>held.graph!.storedAt||row.graph!.storedAt===held.graph!.storedAt&&row.key>held.key)newest.set(row.graph!.slot,row);}
 const protectedKeys=new Set<string>(),due=new Set<string>(),current:RemoteCacheBlobRowV1<R>[]=[];
 for(const row of rows){
  const head=newest.get(row.graph!.slot)!;
  if(head===row)current.push(row);
  else if(graph.now-head.graph!.storedAt>=graph.graceMilliseconds)due.add(row.key);
  else protectedKeys.add(row.key);
 }
 current.sort((left,right)=>(right.accessed-left.accessed)||byKeyOrder(left.key,right.key));
 const counted=new Set<R>();let bytes=0;
 for(const row of rows)if(protectedKeys.has(row.key))for(const hash of new Set(row.refs))if(!counted.has(hash)){counted.add(hash);bytes+=sizeOf(hash);}
 for(const row of current){
  if(bytes>=graph.budgetBytes)break;
  protectedKeys.add(row.key);
  for(const hash of new Set(row.refs))if(!counted.has(hash)){counted.add(hash);bytes+=sizeOf(hash);}
 }
 return {protectedKeys,due,bytes};
}

/** 📐️ Plans the removals that bring the bytes of the blobs the entries reference (each blob once, however many entries share it) down to nine tenths of `bound` when they exceed it: least valuable tier first (stale or unreached, undeclared, declared), then the lowest keep value ({@link keepValueV1}: never read again, idle and large first), least recently used first, ties by key; entries below the minimum age (`young`) go after every other candidate; guarded entries (claimed, in flight, within the grace) and entries without blobs are never taken. With `graph` the entries of the graph class are protected within their reserved bytes (never taken, however the unit outputs press), an entry a newer one of its slot replaced leaves first once the grace after its successor passed, and the entries beyond the reserve compete as declared entries do. */
export function planRemoteCacheBlobBoundV1<R=string>(rows:Iterable<RemoteCacheBlobRowV1<R>>,sizeOf:(hash:R)=>number,bound:number,graph?:RemoteCacheGraphClassV1):RemoteCacheBlobPlanV1{
 const holders=new Map<R,number>(),all=[...rows],weightless=(refs:Iterable<R>):boolean=>{for(const hash of refs)if(sizeOf(hash)!==0)return false;return true;};
 for(const row of all)for(const hash of new Set(row.refs))holders.set(hash,(holders.get(hash)??0)+1);
 let before=0;for(const hash of holders.keys())before+=sizeOf(hash);
 const kept=graph===undefined?undefined:planGraphClassV1(all,sizeOf,graph),protectedKeys=kept===undefined?[]:[...kept.protectedKeys].sort(byKeyOrder),protectedBytes=kept?.bytes??0;
 if(before<=bound)return {before,after:before,keys:[],protectedKeys,protectedBytes,blocked:false};
 const target=Math.floor(bound*LOW_WATER_NUMERATOR/LOW_WATER_DENOMINATOR),keys:string[]=[];let after=before;
 const tierOf=(row:RemoteCacheBlobRowV1<R>)=>kept?.due.has(row.key)===true?0:row.tier;
 const order=all.filter(row=>!row.guarded&&row.refs.length>0&&kept?.protectedKeys.has(row.key)!==true).sort((left,right)=>(Number(left.young===true)-Number(right.young===true))||(tierOf(left)-tierOf(right))||((left.value??0)-(right.value??0))||left.accessed-right.accessed||byKeyOrder(left.key,right.key));
 for(const row of order){
  if(after<=target)break;
  if(weightless(row.refs))continue;
  for(const hash of new Set(row.refs)){const left=holders.get(hash)!-1;holders.set(hash,left);if(left===0)after-=sizeOf(hash);}
  keys.push(row.key);
 }
 return {before,after,keys,protectedKeys,protectedBytes,blocked:after>bound};
}

/** 🥀️ Judges every entry of a scanned store against the synchronized tree: the entries come from the scan and the sidecars (`declaration` is what an entry declared), the tree from `tree`, the tombstones are the blobs of entries an earlier sweep retired. */
export async function judgeRemoteCacheStalenessV1(index:ReadonlyMap<string,unknown>,metas:ReadonlyMap<string,RemoteCacheMetaV1>,input:Readonly<{now:number;graceMilliseconds:number;tree:Pick<TreeDigestsV1,"digest">;toolchains?:ReadonlySet<string>|undefined;retired?:ReadonlyMap<string,StaleCauseV1>|undefined;signal?:AbortSignal|undefined;turn?:()=>Promise<void>|undefined}>):Promise<Map<string,StalenessVerdictV1>>{
 const entries=[...index.keys()].filter(key=>key.split("/")[1]!=="cas").map(key=>{const meta=metas.get(key);return {key,storedAt:meta?.storedAt??0,refs:meta?.refs??[],declaration:meta?.declaration};});
 return judgeStalenessV1(entries,{now:input.now,graceMilliseconds:input.graceMilliseconds,digest:input.tree.digest,toolchains:input.toolchains,retired:input.retired,signal:input.signal,turn:input.turn});
}

/** 🚶️ Walks a store root (`<namespace>/<kind>/<first two characters>/<name>`) without following links, skips the partial-write area, publishes progress and stops when cancelled, and hands every value to `visit` as it is found (nothing is collected, so a store takes the rows into its own index); file times carry the least-recently-used clock. Answers how many values it visited and their bytes. */
export async function walkRemoteCacheDirectoryV1(root:string,visit:(key:string,size:number,accessed:number)=>void,hooks:RemoteCacheWalkHooksV1={}):Promise<RemoteCacheFillV1>{
 let bytes=0,entries=0;
 const walk=async(directory:string,depth:number,prefix:readonly string[]):Promise<void>=>{
  hooks.signal?.throwIfAborted();
  let rows;try{rows=await readdir(directory,{withFileTypes:true});}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return;throw error;}
  const files:string[]=[],width=hooks.concurrency??64;
  for(const row of rows){
   if(depth===0&&row.name.startsWith("."))continue;
   if(depth<3){if(row.isDirectory())await walk(join(directory,row.name),depth+1,[...prefix,row.name]);continue;}
   if(row.isFile())files.push(row.name);
  }
  for(let at=0;at<files.length;at+=width){
   if(at>0&&width<=16)await new Promise<void>(done=>{setImmediate(done);});
   const batch=files.slice(at,at+width),kept=hooks.known===undefined?[]:batch.map(name=>hooks.known!.get([...prefix,name].join("/"))),infos=await Promise.all(batch.map(async(name,offset)=>{if(kept[offset]!==undefined)return undefined;try{return await stat(join(directory,name));}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error;}}));
   batch.forEach((name,offset)=>{const row=kept[offset],info=infos[offset];if(row!==undefined){visit([...prefix,name].join("/"),row.size,row.accessed);bytes+=row.size;entries++;return;}if(info===undefined)return;visit([...prefix,name].join("/"),info.size,info.mtimeMs);bytes+=info.size;entries++;});
   hooks.signal?.throwIfAborted();hooks.onProgress?.("scan",entries,bytes);
  }
 };
 await walk(root,0,[]);hooks.onProgress?.("scan",entries,bytes);return {entries,bytes};
}

/** 🗺️ Walks a store root like {@link walkRemoteCacheDirectoryV1} into one map of rows by key (what a collector from outside works on). */
export async function scanRemoteCacheDirectoryV1(root:string,hooks:RemoteCacheWalkHooksV1={}):Promise<Map<string,{size:number;accessed:number}>>{
 const index=new Map<string,{size:number;accessed:number}>();
 await walkRemoteCacheDirectoryV1(root,(key,size,accessed)=>{index.set(key,{size,accessed});},hooks);return index;
}

const lockBodyV1=():string=>{const own=ownProcessIdentityV1();return `${own.pid}\n${Date.now()}\n${own.startMs}\n`;};
const lockHolderV1=(seen:string):Readonly<{pid:number;startMs:number;started:number}>|undefined=>{const [pid,started,startMs]=seen.split("\n").map(Number),holder=parseProcessIdentityV1({pid,startMs});return holder===undefined||!Number.isFinite(started)?undefined:{...holder,started};};

/** 🔐️ The outcome of asking for a lock: another living process holds it, or it is ours until `release`. */
export type RemoteCacheLockV1=Readonly<{held:true;lock:string}>|Readonly<{held:false;release():Promise<void>}>;

/** 💾️ Takes a named lock of a store root: a file that appears atomically with the owner's process id and time already inside (written beside it and hard-linked into place, so no taker ever sees it empty). A lock of a dead process or older than six hours is taken over by renaming it away, which only one taker can do, and a lock held by a living process is reported instead of waited for. */
export async function acquireRemoteCacheLockV1(root:string,name:string):Promise<RemoteCacheLockV1>{
 const lock=join(root,name),mine=join(root,`.${name}.${process.pid}.${randomUUID()}`),content=lockBodyV1();
 await writeFile(mine,content);
 try{
  for(let attempt=0;attempt<3;attempt++){
   try{await link(mine,lock);return {held:false,release:async()=>{const seen=await readFile(lock,"utf8").catch(()=>undefined);if(seen!==undefined&&Number(seen.split("\n")[0])===process.pid)await unlink(lock).catch(()=>{});}};}
   catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;}
   const seen=await readFile(lock,"utf8").catch(()=>undefined);
   if(seen===undefined)continue;
   const holder=lockHolderV1(seen);
   if(holder!==undefined&&processHolderAliveV1(holder)&&Date.now()-holder.started<STALE_LOCK_MILLISECONDS)return {held:true,lock};
   const aside=`${lock}.stale-${randomUUID()}`;
   try{await rename(lock,aside);}catch{continue;}
   if(await readFile(aside,"utf8").catch(()=>undefined)===seen){await unlink(aside).catch(()=>{});continue;}
   await link(aside,lock).catch(()=>{});await unlink(aside).catch(()=>{});return {held:true,lock};
  }
  return {held:true,lock};
 }finally{await unlink(mine).catch(()=>{});}
}

/** 💓️ Renews a lock this process owns, or takes it back when it names nobody alive (a handover that wrote another pid, a lock the six-hour rule discarded while this process ran): the file is replaced atomically with this process and the time now, so a server that runs for days is never mistaken for a dead one. Answers `false` when another living process owns the lock. */
export async function renewRemoteCacheLockV1(root:string,name:string):Promise<boolean>{
 const lock=join(root,name),seen=await readFile(lock,"utf8").catch(()=>undefined);
 if(seen!==undefined){const holder=lockHolderV1(seen);if(holder!==undefined&&holder.pid!==process.pid&&processHolderAliveV1(holder))return false;}
 const temporary=join(root,`.${name}.${process.pid}.${randomUUID()}`);
 try{await writeFile(temporary,lockBodyV1());await rename(temporary,lock);return true;}catch{await unlink(temporary).catch(()=>{});return false;}
}

/** 🔎️ Finds the action results nobody can use any more (the digests each valid one names are handed to `parsedOut`, so the live references of the same run need no second read of the store): results that are malformed, or whose output blobs left the content store of their namespace. A server keeps its blobs in the host store, outside the directory: `hasBlobs` asks it, and without it a blob missing from the directory counts as gone. */
export async function findDanglingRemoteCacheResultsV1(root:string,index:ReadonlyMap<string,unknown>,hooks:RemoteCacheWalkHooksV1={},hasBlobs?:(hashes:readonly string[])=>Promise<readonly boolean[]>,parsedOut?:Map<string,Readonly<{references:readonly {hash:string}[];trees:readonly RemoteCacheDigestV1[]}>>):Promise<ReadonlySet<string>>{
 const dangling=new Set<string>();let done=0;
 for(const key of index.keys()){
  const [namespace,kind]=key.split("/");
  if(kind!=="ac")continue;
  if(++done%CHECK_EVERY===0){hooks.signal?.throwIfAborted();hooks.onProgress?.("verify",done,0);}
  let bytes;try{bytes=await readFile(join(root,...key.split("/")));}catch{continue;}
  if(bytes.length>MAXIMUM_ACTION_RESULT_BYTES){dangling.add(key);continue;}
  try{
   const parsed=parseRemoteCacheActionResultV1(bytes);
   parsedOut?.set(key,parsed);
   const missing=[...parsed.references,...parsed.trees].filter(value=>!index.has(`${namespace}/cas/${value.hash.slice(0,2)}/${value.hash}`)).map(value=>value.hash);
   if(missing.length>0&&(hasBlobs===undefined||!(await hasBlobs(missing)).every(Boolean)))dangling.add(key);
  }catch{dangling.add(key);}
 }
 hooks.onProgress?.("verify",done,0);return dangling;
}

/** 🧹️ Everything one directory collection needs; `claimed` protects entries an active claim holds, `graceMilliseconds` is the supersession grace, `reclaim` receives the blobs no remaining entry references and answers what it freed. */
export type RemoteCacheCollectionRequestV1=Readonly<{root:string;maximumBytes:number;maximumAgeMilliseconds:number;dryRun:boolean;verifyResults:boolean;now?:number;graceMilliseconds?:number;claimed?:(key:string)=>boolean;reclaim?:(hashes:readonly string[],dryRun:boolean)=>Promise<RemoteCacheFillV1>;hasBlobs?:(hashes:readonly string[])=>Promise<readonly boolean[]>;readTree?:(namespace:string,tree:RemoteCacheDigestV1)=>Promise<Uint8Array|undefined>;staleness?:Readonly<{mode:StalenessModeV1;tree:TreeDigestsV1;toolchains?:ReadonlySet<string>|undefined;examples?:number}>}>&RemoteCacheWalkHooksV1;

const fill=(rows:Iterable<{size:number}>):RemoteCacheFillV1=>{let entries=0,bytes=0;for(const row of rows){entries++;bytes+=row.size;}return {entries,bytes};};

/** 🪪️ The living process that owns the server lock of a store root, when it is not this one: the predecessor a successor of a hand-over waits for. */
export async function remoteCacheServerHolderV1(root:string):Promise<Readonly<{pid:number;startMs:number}>|undefined>{
 const seen=await readFile(join(root,REMOTE_CACHE_SERVER_LOCK_V1),"utf8").catch(()=>undefined),holder=seen===undefined?undefined:lockHolderV1(seen);
 return holder!==undefined&&holder.pid!==process.pid&&processHolderAliveV1(holder)?{pid:holder.pid,startMs:holder.startMs}:undefined;
}

/** 🔒️ Tells whether a living server owns the store root: a collector that cannot see the server's claims leaves supersession to it. */
export async function remoteCacheServerRunningV1(root:string):Promise<boolean>{
 const seen=await readFile(join(root,REMOTE_CACHE_SERVER_LOCK_V1),"utf8").catch(()=>undefined);
 if(seen===undefined)return false;
 const holder=lockHolderV1(seen);
 return holder!==undefined&&processHolderAliveV1(holder)&&Date.now()-holder.started<STALE_LOCK_MILLISECONDS;
}

/** 🗡️ Removes one planned value safely: a stale or budget value with a sidecar is re-checked right before it goes (its sidecar is unchanged, so no store or claim made it current meanwhile, and no claim holds it); `unchanged` is asked last, without an await before the unlink, and keeps a value that was read or replaced since it was judged; the value goes first and its sidecar after, so a crash between the two leaves an orphan sidecar the next scan removes and never a value that is half gone. Answers `removed`, `kept` (re-check refused) or `gone`. */
export async function removeRemoteCacheEntryV1(root:string,drop:RemoteCacheDropV1,hooks:Readonly<{onStep?:(point:RemoteCacheStepV1)=>void;claimed?:(key:string)=>boolean;graceMilliseconds?:number;unchanged?:(()=>boolean)|undefined}>={}):Promise<"removed"|"kept"|"gone">{
 if(drop.storedAt!==undefined){
  const meta=await readRemoteCacheMetaV1(root,drop.key);
  if(meta===undefined||meta.storedAt!==drop.storedAt||hooks.claimed?.(drop.key)===true)return "kept";
  if(drop.reason==="stale"&&hooks.graceMilliseconds!==undefined&&Date.now()-meta.storedAt<hooks.graceMilliseconds)return "kept";
 }
 hooks.onStep?.("before-unlink");
 if(hooks.unchanged?.()===false)return "kept";
 try{await unlink(join(root,...drop.key.split("/")));}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;await removeRemoteCacheMetaV1(root,drop.key);return "gone";}
 hooks.onStep?.("after-unlink");
 await removeRemoteCacheMetaV1(root,drop.key);hooks.onStep?.("after-meta");
 return "removed";
}

/** 🔗️ The blobs that remain referenced after a removal: the sidecar references of slotted entries and the references read from the other entries. */
export async function liveRemoteCacheReferencesV1(root:string,remaining:Iterable<string>,metas:ReadonlyMap<string,RemoteCacheMetaV1>,signal?:AbortSignal,readTree?:RemoteCacheCollectionRequestV1["readTree"],known?:ReadonlyMap<string,Readonly<{references:readonly {hash:string}[];trees:readonly RemoteCacheDigestV1[]}>>):Promise<Set<string>>{
 const live=new Set<string>();let done=0;
 for(const key of remaining){
  const meta=metas.get(key);
  if(meta){for(const hash of meta.refs)live.add(hash);continue;}
  const [namespace,kind]=key.split("/");if(kind!=="ac"&&kind!=="nx")continue;
  const seen=known?.get(key);if(seen!==undefined){if(++done%CHECK_EVERY===0)signal?.throwIfAborted();for(const hash of await expandRemoteCacheReferencesV1(join(root,...key.split("/")),seen,readTree&& (tree=>readTree(namespace!,tree))))live.add(hash);continue;}
  if(++done%CHECK_EVERY===0)signal?.throwIfAborted();
  for(const hash of await readRemoteCacheReferencesV1(join(root,...key.split("/")),kind,parseRemoteCacheActionResultV1,readTree&& (tree=>readTree(namespace!,tree))))live.add(hash);
 }
 return live;
}

/** ☁️ Collects a store directory the way a running server would, from outside: scans it, finds unusable action results and ended output, plans supersession, age and least-valuable removals against the bound and, unless the request only plans, removes them, then offers the blobs no remaining entry references to `reclaim`. It holds the collector lock while removing and answers `locked` when another collector is running; removals are individually atomic, so cancelling or crashing at any point leaves a readable store. While a living server owns the directory its claims are unknown here, so supersession is left to the server (`deferred`). */
export async function collectRemoteCacheDirectoryV1(request:RemoteCacheCollectionRequestV1):Promise<Readonly<{locked:true;lock:string}>|Readonly<{locked:false;value:RemoteCacheCollectionReportV1}>>{
 const run=async():Promise<RemoteCacheCollectionReportV1>=>{
  const hooks:RemoteCacheWalkHooksV1={...request.signal?{signal:request.signal}:{},...request.onProgress?{onProgress:request.onProgress}:{}};
  const index=await scanRemoteCacheDirectoryV1(request.root,hooks),scanned=fill(index.values()),parsed=new Map<string,Readonly<{references:readonly {hash:string}[];trees:readonly RemoteCacheDigestV1[]}>>(),dangling=request.verifyResults?await findDanglingRemoteCacheResultsV1(request.root,index,hooks,request.hasBlobs,parsed):new Set<string>();
  const deferred=request.claimed===undefined&&await remoteCacheServerRunningV1(request.root),metas=await scanRemoteCacheMetaV1(request.root,index,request.signal);
  const rows=[...index].map(([key,row])=>({key,...row})),now=request.now??Date.now(),grace=request.graceMilliseconds??SLOT_GRACE_MILLISECONDS_V1;
  const judged=deferred||request.staleness===undefined||request.staleness.mode==="off"?undefined:await judgeRemoteCacheStalenessV1(index,metas,{now,graceMilliseconds:grace,tree:request.staleness.tree,toolchains:request.staleness.toolchains,signal:request.signal});
  const slicer=createCasSlicerV1(8),ended=deferred?new Map<string,number>():await new RemoteCacheEndedOutputV1().judge({extent:rows.length,at:position=>{const row=rows[position]!,meta=metas.get(row.key),seen=parsed.get(row.key);return row.key.split("/")[1]!=="ac"?undefined:{key:row.key,size:row.size,accessed:row.accessed,stamp:meta?.storedAt??0,declared:meta?.declaration!==undefined,referenced:(meta?.refs.length??0)>0||(seen?.references.length??0)+(seen?.trees.length??0)>0};},read:key=>readFile(join(request.root,...key.split("/"))).catch(()=>undefined),now,guarded:request.claimed,turn:()=>slicer.turn(),stopped:()=>request.signal?.aborted===true});
  request.signal?.throwIfAborted();
  const retention:RemoteCacheRetentionV1|undefined=deferred?undefined:{ended,metas,graceMilliseconds:grace,...request.claimed?{claimed:request.claimed}:{},...judged&&request.staleness!.mode==="enforce"?{verdicts:judged}:{}};
  const plan=planRemoteCacheCollectionV1(rows,{maximumBytes:request.maximumBytes,maximumAgeMilliseconds:request.maximumAgeMilliseconds,now},dangling,retention),counts={dangling:0,stale:0,age:0,budget:0,"ended-output":0},dropped=new Set<string>(),sizes=new Map(plan.map(drop=>[drop.key,drop.size]));
  let done=0,bytes=0,entries=0;
  for(const drop of plan){
   if(request.dryRun){counts[drop.reason]++;bytes+=drop.size;entries++;dropped.add(drop.key);continue;}
   request.signal?.throwIfAborted();
   const judgedAt=drop.reason==="ended-output"?ended.get(drop.key):undefined;
   const outcome=await removeRemoteCacheEntryV1(request.root,drop,{...request.onStep?{onStep:request.onStep}:{},...request.claimed?{claimed:request.claimed}:{},graceMilliseconds:grace,unchanged:judgedAt===undefined?undefined:()=>{try{return statSync(join(request.root,...drop.key.split("/"))).mtimeMs===judgedAt;}catch{return true;}}});
   if(outcome==="removed"){counts[drop.reason]++;bytes+=sizes.get(drop.key)!;entries++;dropped.add(drop.key);}
   if(++done%CHECK_EVERY===0)request.onProgress?.("remove",done,bytes);
  }
  request.onProgress?.("remove",plan.length,bytes);
  let reclaimed:RemoteCacheFillV1={entries:0,bytes:0};
  if(request.reclaim&&dropped.size>0){
   const candidates=new Set<string>();for(const key of dropped){const meta=metas.get(key);if(meta)for(const hash of meta.refs)candidates.add(hash);}
   if(candidates.size>0){
    const live=await liveRemoteCacheReferencesV1(request.root,[...index.keys()].filter(key=>!dropped.has(key)),metas,request.signal,request.readTree,parsed);
    reclaimed=await request.reclaim([...candidates].filter(hash=>!live.has(hash)),request.dryRun);
   }
  }
  const staleness=judged===undefined?undefined:stalenessReportV1({mode:request.staleness!.mode,now,verdicts:judged,retired:counts.stale,refused:{},examples:request.staleness!.examples??5});
  return {version:1,dryRun:request.dryRun,scanned,removed:{entries,bytes,...counts},remaining:{entries:scanned.entries-entries,bytes:scanned.bytes-bytes},reclaimed,deferred,...staleness===undefined?{}:{staleness}};
 };
 if(request.dryRun)return {locked:false,value:await run()};
 const lock=await acquireRemoteCacheLockV1(request.root,REMOTE_CACHE_COLLECTOR_LOCK_V1);
 if(lock.held)return {locked:true,lock:lock.lock};
 try{return {locked:false,value:await run()};}finally{await lock.release();}
}
