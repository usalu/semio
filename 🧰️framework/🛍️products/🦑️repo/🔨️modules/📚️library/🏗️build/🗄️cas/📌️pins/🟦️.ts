import {casStoredV1} from "../🗜️packed/🟦️.ts";
import {casSpaceTakenV1} from "../📏️space/🟦️.ts";
import {appendFile,lstat,mkdir,open,readdir,rename,unlink,writeFile} from "node:fs/promises";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import type {CasPolicyV1} from "../🧬️schema/🟦️.ts";
import {createCasSlicerV1,type CasSlicerV1} from "../⏳️slices/🟦️.ts";
import {processIdentityForPidV1,requireProcessIdentityV1,processHolderAliveV1} from "../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

const HOLDER=new RegExp(schema.definitions.PinFile.properties.holder.pattern,"u"),DIGEST=new RegExp(schema.definitions.Digest.pattern,"u");
type LeaseSegmentEndV1=Readonly<{size:number;until:number;lines:number}>;

/** 📌️ Directory of the pin files of the store; one file per holder, rewritten atomically. */
export const casPinDirectoryV1=(root:string):string=>join(root,"v1","p");

/** 📌️ Pins `digests` for `holder` until `nowMs + ttlMs` (capped by the policy's lease maximum); a pin or lease protects objects from eviction, and a holder that died loses it at once. Re-pinning with the same holder replaces its earlier set (renewal). The set may hold a few hundred thousand digests: it is validated, deduplicated and ordered in slices of `slicer` (bucketed by the first two hex digits, so the order is the plain sorted one) and written as one piece, so the event loop of a server that pins its whole index is never held for seconds. */
export async function pinCasV1(root:string,policy:Pick<CasPolicyV1,"leaseMaxMs">,holder:string,digests:readonly string[],ttlMs:number,nowMs:number,pid:number=process.pid,slicer?:CasSlicerV1):Promise<void>{
 if(!HOLDER.test(holder))throw refuseBuildV1("invalid","cas.valid-pin-holder-required");
 const turn=slicer??createCasSlicerV1(8),buckets=new Map<string,Set<string>>();
 for(const digest of digests){
  if(!DIGEST.test(digest))throw refuseBuildV1("invalid","cas.valid-digest-required");
  const prefix=digest.slice(0,2);let bucket=buckets.get(prefix);if(bucket===undefined)buckets.set(prefix,bucket=new Set());bucket.add(digest);
  await turn.turn();
 }
 const pieces:string[]=[];
 for(const prefix of [...buckets.keys()].sort()){const sorted=[...buckets.get(prefix)!].sort();pieces.push(JSON.stringify(sorted).slice(1,-1));await turn.turn();}
 const directory=casPinDirectoryV1(root);await mkdir(directory,{recursive:true});
 const identity=processIdentityForPidV1(pid),head=JSON.stringify({version:1,holder,pid:identity.pid,startMs:identity.startMs,expiresAtMs:nowMs+Math.min(Math.max(ttlMs,0),policy.leaseMaxMs)}).slice(0,-1),body=`${head},"digests":[${pieces.filter(piece=>piece!=="").join(",")}]}`,temporary=join(directory,`.${holder}.${process.pid}.${Math.random().toString(36).slice(2)}`);
 await writeFile(temporary,body);await rename(temporary,join(directory,holder+".json"));
}

/** 🔓️ Releases every pin of a holder. */
export async function releaseCasPinsV1(root:string,holder:string):Promise<void>{
 if(!HOLDER.test(holder))throw refuseBuildV1("invalid","cas.valid-pin-holder-required");
 await unlink(join(casPinDirectoryV1(root),holder+".json")).catch(()=>undefined);
}

/** 🔎️ Reads the digests that are pinned at `nowMs` by a live holder with an unexpired lease; expired or orphaned pin files are removed. */
export async function readCasPinsV1(root:string,nowMs:number):Promise<Map<string,string>>{
 const pinned=new Map<string,string>(),directory=casPinDirectoryV1(root);let names:string[];
 try{names=await readdir(directory);}catch{return pinned;}
 for(const name of names){
  if(!name.endsWith(".json")||name.startsWith("."))continue;
  const file=join(directory,name);let pin:{holder?:string;pid?:number;startMs?:number;expiresAtMs?:number;digests?:unknown};
  try{pin=JSON.parse(await readFile(file,"utf8"));}catch{continue;}
  const identity=requireProcessIdentityV1(pin,"cas pin "+name);
  if(!(Number(pin.expiresAtMs)>nowMs)||!processHolderAliveV1(identity)){await unlink(file).catch(()=>undefined);continue;}
  if(Array.isArray(pin.digests))for(const digest of pin.digests)if(typeof digest==="string"&&DIGEST.test(digest)&&!pinned.has(digest))pinned.set(digest,String(pin.holder));
 }
 return pinned;
}

/** 🔖️ A fingerprint of the pin files (name, inode, size and time of change), read without opening them: pins are published by rename, so it differs whenever a holder pinned or released anything. */
export async function stampCasPinsV1(root:string):Promise<string>{
 const directory=casPinDirectoryV1(root);let names:string[];
 try{names=await readdir(directory);}catch{return "";}
 const rows=await Promise.all(names.filter(name=>name.endsWith(".json")&&!name.startsWith(".")).sort().map(async name=>{try{const info=await lstat(join(directory,name));return `${name}:${info.ino}:${info.size}:${info.mtimeMs}`;}catch{return name;}}));
 return rows.join("|");
}

/** 📏️ Counts bytes taken (the measure of the evictable bytes they are taken from) newly protected since a census, conservatively including renewed holders and stopping at the offered amount. */
export async function casPinnedBytesSinceV1(root:string,policy:Pick<CasPolicyV1,"fanOutHexLength">,sinceMs:number,knownHolders:ReadonlySet<string>,nowMs:number,limit:number):Promise<number>{
 const directory=casPinDirectoryV1(root),digests=new Set<string>();let names:string[];
 try{names=await readdir(directory);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return 0;return limit;}
 for(const name of names){
  if(!name.endsWith(".json")||name.startsWith("."))continue;
  const file=join(directory,name);let pin:{holder?:string;pid?:number;startMs?:number;expiresAtMs?:number;digests?:unknown};
  try{
   const info=await lstat(file);pin=JSON.parse(await readFile(file,"utf8"));
   if(knownHolders.has(String(pin.holder))&&info.mtimeMs<sinceMs)continue;
   if(!(Number(pin.expiresAtMs)>nowMs)||!processHolderAliveV1(requireProcessIdentityV1(pin,"cas pin "+name)))continue;
   if(!Array.isArray(pin.digests))return limit;
   for(const digest of pin.digests)if(typeof digest==="string"&&DIGEST.test(digest))digests.add(digest);else return limit;
  }catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")continue;return limit;}
 }
 let bytes=0;
 for(const digest of digests){
  try{const found=await casStoredV1(join(root,"v1","o",digest.slice(0,policy.fanOutHexLength),digest.slice(policy.fanOutHexLength)));if(found!==undefined)bytes+=casSpaceTakenV1(found);}catch{return limit;}
  if(bytes>=limit)return limit;
 }
 return bytes;
}

type HeldCasPinsV1={digests:Set<string>;lastWrite:Promise<void>;queued:boolean;leaseMaxMs:number};
const holds=new Map<string,HeldCasPinsV1>();

function publishHeldCasPinsV1(root:string,holder:string,hold:HeldCasPinsV1,leaseMaxMs:number):Promise<void>{
 hold.leaseMaxMs=leaseMaxMs;
 if(hold.queued)return hold.lastWrite;
 hold.queued=true;
 hold.lastWrite=hold.lastWrite.then(()=>{
  hold.queued=false;
  const {digests,leaseMaxMs}=hold;
  return pinCasV1(root,{leaseMaxMs},holder,[...digests],leaseMaxMs,Date.now()).catch(()=>undefined);
 });
 return hold.lastWrite;
}

/** 🪢️ Holds digests for the life of this process, dropping the least recently named above `maximum`. Updates and renewals coalesce behind the current write and publish the latest set in order. A failed write keeps the prior pin. */
export async function holdCasPinsV1(root:string,policy:Pick<CasPolicyV1,"leaseMaxMs">,holder:string,digests:Iterable<string>,maximum:number=65536):Promise<void>{
 const key=root+"\0"+holder;
 let hold=holds.get(key);
 if(!hold){
  const created:HeldCasPinsV1={digests:new Set(),lastWrite:Promise.resolve(),queued:false,leaseMaxMs:policy.leaseMaxMs};
  const renew=setInterval(()=>{void publishHeldCasPinsV1(root,holder,created,policy.leaseMaxMs);},Math.max(1,Math.floor(policy.leaseMaxMs/3)));
  renew.unref?.();holds.set(key,hold=created);
 }
 const set=hold.digests;
 for(const digest of digests){set.delete(digest);set.add(digest);}
 while(set.size>maximum)set.delete(set.values().next().value!);
 await publishHeldCasPinsV1(root,holder,hold,policy.leaseMaxMs);
}

/** ⏳️ The request header with which a client marks a blob as an input of one action (value `input`): the cache server leases it instead of treating it like a published output. */
export const CAS_LEASE_HEADER_V1="x-semio-lease";

/** ⏳️ Reads the lease header: `input` marks an input of an anonymous action, `input:<action>` of the named one (`action` is what lets two actions that share a blob end their leases independently); anything else is not a lease. */
export function parseCasLeaseHeaderV1(value:string|null):Readonly<{action:string}>|undefined{
 if(value==="input")return Object.freeze({action:""});
 const action=value?.startsWith("input:")?value.slice(6):undefined;
 return action!==undefined&&HOLDER.test(action)?Object.freeze({action}):undefined;
}

/** ⏳️ Directory of the transient lease segments of the store: one append-only file per writer process, a line `{d,u}` per digest and lease expiry. */
export const casTransientDirectoryV1=(root:string):string=>join(root,"v1","x");

/** ⏳️ Leases blobs that are inputs of one action (not outputs): they are protected until `nowMs + ttlMs` (the action runs, plus a grace) and are the first the collector takes after that, unless something read them later. A lease names the `action` that holds it (blobs shared by two actions are protected until both ended); a new lease of the same action replaces its earlier one (renewal). Never pins: outputs are pinned, inputs only lease. */
export async function leaseCasTransientV1(root:string,policy:Pick<CasPolicyV1,"transientLeaseMs">&Partial<Pick<CasPolicyV1,"transientSegmentBytes">>,writer:string,digests:readonly string[],nowMs:number,ttlMs:number=policy.transientLeaseMs,action:string=""):Promise<void>{
 await appendCasTransientsV1(root,policy,writer,digests,nowMs,ttlMs,action,false);
}

/** 🔓️ Ends the leases `action` holds on inputs whose action ended: they now run only `transientGraceMs` longer (a retry of the action leases again) unless another action still holds the blob, after which the blobs are the first the collector takes. Never deletes a blob and never touches a pin. */
export async function releaseCasTransientV1(root:string,policy:Pick<CasPolicyV1,"transientLeaseMs"|"transientGraceMs">&Partial<Pick<CasPolicyV1,"transientSegmentBytes">>,writer:string,digests:readonly string[],nowMs:number,action:string=""):Promise<void>{
 await appendCasTransientsV1(root,policy,writer,digests,nowMs,policy.transientGraceMs,action,true);
}

async function appendCasTransientsV1(root:string,policy:Pick<CasPolicyV1,"transientLeaseMs">&Partial<Pick<CasPolicyV1,"transientSegmentBytes">>,writer:string,digests:readonly string[],nowMs:number,ttlMs:number,action:string,release:boolean):Promise<void>{
 if(!HOLDER.test(writer))throw refuseBuildV1("invalid","cas.valid-lease-writer-required");
 if(action!==""&&!HOLDER.test(action))throw refuseBuildV1("invalid","cas.valid-lease-action-required");
 for(const digest of digests)if(!DIGEST.test(digest))throw refuseBuildV1("invalid","cas.valid-digest-required");
 if(digests.length===0)return;
 const directory=casTransientDirectoryV1(root),until=nowMs+Math.min(Math.max(ttlMs,0),policy.transientLeaseMs*4);
 await mkdir(directory,{recursive:true});
 const text=[...new Set(digests)].map(d=>JSON.stringify({d,u:until,a:nowMs,...action===""?{}:{h:action},...release?{x:1}:{}})+"\n").join("");
 await appendFile(join(directory,await segmentOfWriterV1(directory,writer,Buffer.byteLength(text),policy.transientSegmentBytes??CAS_TRANSIENT_SEGMENT_BYTES_V1,new Set(digests).size,until)),text);
}

/** 🔄️ The size from which a writer starts a new lease segment, so that a long-lived writer never grows one file without bound and closed segments can be compacted (declared as `Policy.transientSegmentBytes`). */
export const CAS_TRANSIENT_SEGMENT_BYTES_V1=8388608;
type WriterSegmentV1={name:string;bytes:number;lines:number;until:number|undefined};
const writerSegments=new Map<string,WriterSegmentV1>();

/** 🔚️ The suffix of the end marker beside a closed lease segment (`<segment>.jsonl.end`, schema `LeaseSegmentEnd`). */
const SEGMENT_END_SUFFIX_V1=".end";

async function writeSegmentEndV1(directory:string,segment:WriterSegmentV1):Promise<void>{
 if(segment.until===undefined)return;
 const path=join(directory,segment.name+SEGMENT_END_SUFFIX_V1),temporary=join(directory,`.${segment.name}${SEGMENT_END_SUFFIX_V1}.${process.pid}`);
 try{await writeFile(temporary,JSON.stringify({version:1,size:segment.bytes,until:segment.until,lines:segment.lines}));await rename(temporary,path);}catch{await unlink(temporary).catch(()=>undefined);}
}

async function readSegmentEndV1(path:string):Promise<LeaseSegmentEndV1|undefined>{
 try{
  const row=JSON.parse(await readFile(path+SEGMENT_END_SUFFIX_V1,"utf8")) as {version?:unknown;size?:unknown;until?:unknown;lines?:unknown};
  return row.version===1&&Number.isSafeInteger(row.size)&&Number.isSafeInteger(row.until)&&Number.isSafeInteger(row.lines)?Object.freeze({size:row.size as number,until:row.until as number,lines:row.lines as number}):undefined;
 }catch{return undefined;}
}

async function segmentOfWriterV1(directory:string,writer:string,adding:number,limit:number,lines:number,until:number):Promise<string>{
 const key=directory+"\0"+writer;let segment=writerSegments.get(key);
 if(segment===undefined){const info=await lstat(join(directory,writer+".jsonl")).catch(()=>undefined);segment={name:writer+".jsonl",bytes:info?.size??0,lines:0,until:info===undefined?0:undefined};}
 const closed=segment.bytes>=limit?segment:undefined;
 if(closed!==undefined)segment={name:`${writer}.${Date.now().toString(36)}.jsonl`,bytes:0,lines:0,until:0};
 segment={name:segment.name,bytes:segment.bytes+adding,lines:segment.lines+lines,until:segment.until===undefined?undefined:Math.max(segment.until,until)};writerSegments.set(key,segment);
 if(closed!==undefined)await writeSegmentEndV1(directory,closed);
 return segment.name;
}

/** ⏳️ How long a read of the leases is answered again as it was while no segment grew (a lease that ended in between is settled by the next read). */
const SETTLE_INTERVAL_MS_V1=1000;

/** ⏳️ How long after its expiry a lease may still be changed by a line that is read late (lines are appended when the lease is granted, so a minute covers the order of two segments); only a lease older than that is settled. */
const SETTLE_MARGIN_MS_V1=60000;
type SegmentCursorV1={ino:number;offset:number};
type LeaseRowV1={at:number;until:number};
type LeaseStateV1={files:Map<string,SegmentCursorV1>;rows:Map<string,Map<string,LeaseRowV1>>;settled:Map<string,number>;work:{lines:number;digests:number};requester:number;leases:Map<string,number>;touched:Set<string>;result:Map<string,number>|undefined;settledAt:number;horizon:number};
const leaseStates=new Map<string,LeaseStateV1>(),leaseReads=new Map<string,Promise<ReadonlyMap<string,number>>>();

/** 🗓️ How long after its expiry a settled lease is still remembered: as long as compaction keeps its lines (segments nobody appended to for two transient leases), after which the object is a plain candidate of the collector, so the settled digests follow the segments instead of every digest the process ever saw. */
const SETTLED_RETENTION_MS_V1=2*schema.definitions.Policy.const.transientLeaseMs;

/** 🗓️ How long after its last write a segment cannot hold a lease in force any more: a lease runs at most four transient leases from the moment its line was appended (`appendCasTransientsV1`), plus the settle margin; such a segment is neither read nor folded and the compaction removes it by its modification time alone. */
const SEGMENT_ENDED_AGE_MS_V1=4*schema.definitions.Policy.const.transientLeaseMs+SETTLE_MARGIN_MS_V1;

/** 🧽️ Forgets what the process holds of the lease segments of one root (the next read reads them again): the memory a cache server gives back under pressure. */
export function dropCasTransientsCacheV1(root:string):void{leaseStates.delete(root);}

/** 📏️ The most digests, actions and settled digests the lease state of this process holds, counted for the status of a server. */
export function casTransientsCacheSizeV1(root:string):Readonly<{digests:number;settled:number}>{const state=leaseStates.get(root);return Object.freeze({digests:state?.rows.size??0,settled:state?.settled.size??0});}

/** 🔬️ The work the lease state of a root did since it was built: lines parsed and digests whose lease was recomputed, so a test judges the cost of a read by what it did and not by the clock of a loaded host. */
export function casTransientsWorkV1(root:string):Readonly<{lines:number;digests:number;actions:number}>{const state=leaseStates.get(root);let actions=0;if(state!==undefined)for(const rows of state.rows.values())actions+=rows.size;return Object.freeze({lines:state?.work.lines??0,digests:state?.work.digests??0,actions});}

function foldLeaseLineV1(rows:LeaseStateV1["rows"],line:string,touched:Set<string>):number{
 if(line==="")return 0;
 try{
  const row=JSON.parse(line) as {d?:unknown;u?:unknown;a?:unknown;h?:unknown};
  if(typeof row.d!=="string"||!DIGEST.test(row.d)||typeof row.u!=="number")return 0;
  const at=typeof row.a==="number"?row.a:0,action=typeof row.h==="string"?row.h:"";let actions=rows.get(row.d);
  if(actions===undefined)rows.set(row.d,actions=new Map());
  touched.add(row.d);
  const held=actions.get(action);
  if(held===undefined||at>held.at)actions.set(action,{at,until:row.u});else if(at===held.at)held.until=Math.max(held.until,row.u);
  return at;
 }catch{return 0;}
}

/** ⏳️ Reads the leases: per digest and holding action the latest line (by its time; a release is such a line with its short grace), then the latest expiry over the actions, over every segment; unreadable lines are skipped. Segments are append-only, so a segment already read is read again only from the byte after its last complete line (a rewritten, shrunk or replaced segment starts the root over): a collection that asks again at every shard costs the new bytes, not the whole history. A digest whose every lease ended `settleMarginMs` ago (before `nowMs` and before the newest line read, so a ledger written in the past is never judged by today's clock) is settled to its latest expiry and its per-action rows are dropped, so the memory of the state follows the leases in force and one number per digest ever leased, not every line of the segments; the answer is the same map until a segment grows (at most one second), so repeated asks build no map. */
export function readCasTransientsV1(root:string,requesterLeaseMs:number=REQUESTER_LEASE_MS_V1,slicer:CasSlicerV1=createCasSlicerV1(8),nowMs:number=Date.now(),settleMarginMs:number=SETTLE_MARGIN_MS_V1):Promise<ReadonlyMap<string,number>>{
 const read=(leaseReads.get(root)??Promise.resolve(new Map())).catch(()=>undefined).then(()=>readCasTransientsOnceV1(root,requesterLeaseMs,slicer,nowMs,settleMarginMs));
 const tail=read.finally(()=>{if(leaseReads.get(root)===tail)leaseReads.delete(root);});
 leaseReads.set(root,tail);
 return read;
}

async function readCasTransientsOnceV1(root:string,requesterLeaseMs:number,slicer:CasSlicerV1,nowMs:number,settleMarginMs:number):Promise<ReadonlyMap<string,number>>{
 const directory=casTransientDirectoryV1(root);let names:string[];
 try{names=(await readdir(directory)).filter(name=>name.endsWith(".jsonl")).sort();}catch{leaseStates.delete(root);return new Map();}
 let state=leaseStates.get(root);const infos=new Map<string,{ino:number;size:number}>(),realNow=Math.min(nowMs,Date.now());
 for(const name of names)try{
  const info=await lstat(join(directory,name)),folded=state?.files.has(name)===true;
  if(!folded){
   if(realNow-info.mtimeMs>SEGMENT_ENDED_AGE_MS_V1)continue;
   const end=await readSegmentEndV1(join(directory,name));
   if(end!==undefined&&end.size===info.size&&end.until+SETTLE_MARGIN_MS_V1<=nowMs)continue;
  }
  infos.set(name,{ino:info.ino,size:info.size});
 }catch{}
 if(state!==undefined)for(const [name,cursor] of state.files){const info=infos.get(name);if(info===undefined||info.ino!==cursor.ino||info.size<cursor.offset){state=undefined;break;}}
 if(state!==undefined&&state.requester!==requesterLeaseMs)state=undefined;
 if(state===undefined){state={files:new Map(),work:{lines:0,digests:0},requester:requesterLeaseMs,rows:new Map(),settled:new Map(),leases:new Map(),touched:new Set(),result:undefined,settledAt:Number.NEGATIVE_INFINITY,horizon:0};}
 leaseStates.set(root,state);
 for(const [name,info] of infos){
  const cursor=state.files.get(name)??{ino:info.ino,offset:0};
  if(info.size<=cursor.offset){state.files.set(name,cursor);continue;}
  let handle;try{handle=await open(join(directory,name),"r");}catch{continue;}
  try{
   const buffer=Buffer.allocUnsafe(info.size-cursor.offset),{bytesRead}=await handle.read(buffer,0,buffer.length,cursor.offset),end=buffer.subarray(0,bytesRead).lastIndexOf(10);
   if(end>=0){for(const line of buffer.subarray(0,end).toString("utf8").split("\n")){state.work.lines++;state.horizon=Math.max(state.horizon,foldLeaseLineV1(state.rows,line,state.touched));await slicer.turn();}cursor.offset+=end+1;state.result=undefined;}
   state.files.set(name,cursor);
  }catch{}finally{await handle.close().catch(()=>undefined);}
 }
 const sweepDue=nowMs<state.settledAt||nowMs-state.settledAt>=SETTLE_INTERVAL_MS_V1;
 if(state.result!==undefined&&state.touched.size===0&&!sweepDue)return state.result;
 const current=state,leaseOf=(digest:string):void=>{
  current.work.digests++;
  const actions=current.rows.get(digest);let until=current.settled.get(digest)??0;
  if(actions!==undefined)for(const [action,row] of actions){const bound=casLeaseUntilV1(action,row,actions,requesterLeaseMs);if(bound>until)until=bound;}
  if(until>0||(actions===undefined&&current.settled.has(digest)))current.leases.set(digest,until);else current.leases.delete(digest);
 };
 for(const digest of state.touched){leaseOf(digest);await slicer.turn();}
 state.touched.clear();
 if(sweepDue){
  const horizon=Math.min(nowMs,state.horizon);
  for(const [digest,actions] of state.rows){
   let folded=0;const ended:string[]=[];
   for(const [action,row] of actions){if(action.startsWith(CAS_OPERATION_LEASE_PREFIX_V1))continue;const bound=casLeaseUntilV1(action,row,actions,requesterLeaseMs);if(bound+settleMarginMs<=horizon){if(bound>folded)folded=bound;ended.push(action);}}
   for(const [action,row] of actions){if(!action.startsWith(CAS_OPERATION_LEASE_PREFIX_V1)||row.until+settleMarginMs>horizon)continue;const requester=action.slice(CAS_OPERATION_LEASE_PREFIX_V1.length);if(!actions.has(requester)||ended.includes(requester)){if(row.until>folded)folded=row.until;ended.push(action);}}
   if(ended.length>0){for(const action of ended)actions.delete(action);state.settled.set(digest,Math.max(state.settled.get(digest)??0,folded));if(actions.size===0)state.rows.delete(digest);}
   await slicer.turn();
  }
  for(const [digest,until] of state.settled){if(until+SETTLED_RETENTION_MS_V1<horizon){state.settled.delete(digest);if(state.rows.has(digest))leaseOf(digest);else state.leases.delete(digest);}await slicer.turn();}
  state.settledAt=nowMs;
 }
 state.result=new Map(state.leases);
 return state.result;
}

/** ⏳️ The expiry one lease line grants: the scheduler's operation lease (`op-<action>`) as written, renewed while the operation lives; a requester's lease (`<action>` or anonymous) at most `requesterLeaseMs` after it was taken, and never past the operation lease of the same action once the scheduler holds that operation, so a client that asks for a long fixed lease cannot keep inputs beyond the upload, the operation and the grace.
 * @see ../../🌐️remote-execution/🗓️scheduler/🔐️input-leases/🟦️.ts */
export function casLeaseUntilV1(action:string,row:Readonly<{at:number;until:number}>,actions:ReadonlyMap<string,Readonly<{at:number;until:number}>>,requesterLeaseMs:number):number{
 if(action.startsWith(CAS_OPERATION_LEASE_PREFIX_V1))return row.until;
 const bounded=Math.min(row.until,row.at+requesterLeaseMs),operation=action===""?undefined:actions.get(CAS_OPERATION_LEASE_PREFIX_V1+action);
 return operation!==undefined&&operation.at>=row.at?Math.min(bounded,operation.until):bounded;
}

/** ⏳️ The prefix of the lease action under which the scheduler holds the inputs of one operation for its lifetime. */
export const CAS_OPERATION_LEASE_PREFIX_V1="op-";
const REQUESTER_LEASE_MS_V1=schema.definitions.Policy.const.requesterLeaseMs;

/** 🧹️ Drops what no longer matters from the lease segments, so the segments, and with them the fold of every process that starts, stay as small as the leases in force: a segment with an end marker at its current size whose last lease ended is removed without reading it; a segment nobody wrote to for four transient leases (plus the settle margin) holds no lease in force and is removed by its modification time alone; a segment nobody appended to for two transient leases loses its lines whose lease ended or whose blob is gone (`exists` false) and gets an end marker, an empty one is removed. At most `maxReads` segments are read per call (default all) and the lines are read in slices, so a periodic tick never holds the event loop. Returns the lines removed (segments removed unread count the lines their marker names, none when it names none).
 * @see ../🚦️guard/🟦️.ts */
export async function compactCasTransientsV1(root:string,policy:Pick<CasPolicyV1,"transientLeaseMs">,nowMs:number,exists:(digest:string)=>Promise<boolean>,options:Readonly<{maxReads?:number;signal?:AbortSignal;slicer?:CasSlicerV1}>={}):Promise<number>{
 const directory=casTransientDirectoryV1(root),slicer=options.slicer??createCasSlicerV1(8);let names:string[],removed=0,reads=0;
 try{names=await readdir(directory);}catch{return 0;}
 const present=new Set(names),drop=async(path:string):Promise<void>=>{await unlink(path).catch(()=>undefined);await unlink(path+SEGMENT_END_SUFFIX_V1).catch(()=>undefined);};
 for(const name of names){
  options.signal?.throwIfAborted();
  if(name.endsWith(SEGMENT_END_SUFFIX_V1)&&!name.startsWith(".")){if(!present.has(name.slice(0,-SEGMENT_END_SUFFIX_V1.length)))await unlink(join(directory,name)).catch(()=>undefined);continue;}
  if(!name.endsWith(".jsonl"))continue;
  const path=join(directory,name);let info;try{info=await lstat(path);}catch{continue;}
  const end=await readSegmentEndV1(path);
  if(end!==undefined&&end.size===info.size){if(end.until+SETTLE_MARGIN_MS_V1<=nowMs){await drop(path);removed+=end.lines;}continue;}
  if(nowMs-info.mtimeMs>=policy.transientLeaseMs*4+SETTLE_MARGIN_MS_V1){await drop(path);continue;}
  if(nowMs-info.mtimeMs<policy.transientLeaseMs*2||reads>=(options.maxReads??Number.POSITIVE_INFINITY))continue;
  reads++;
  let text:string;try{text=await readFile(path,"utf8");}catch{continue;}
  const kept:string[]=[];let total=0,until=0;
  for(const line of text.split("\n")){
   if(line==="")continue;
   total++;
   try{const row=JSON.parse(line) as {d:string;u?:number};if(!(typeof row.u==="number"&&row.u<=nowMs)&&await exists(row.d)){kept.push(line);until=Math.max(until,row.u??Number.MAX_SAFE_INTEGER);}else removed++;}catch{removed++;}
   await slicer.turn();
  }
  if(kept.length===0){await drop(path);continue;}
  let size=info.size;
  if(kept.length!==total){
   const body=kept.join("\n")+"\n",temporary=join(directory,`.${name}.${process.pid}`);
   try{await writeFile(temporary,body);await rename(temporary,path);size=Buffer.byteLength(body);}catch{await unlink(temporary).catch(()=>undefined);continue;}
  }
  await writeSegmentEndV1(directory,{name,bytes:size,lines:kept.length,until});
 }
 return removed;
}

/** ⏳️ A cheap stamp of the lease segments (names, sizes, modification times) that changes whenever a lease was appended, so a long collection reads the segments again only then. */
export async function stampCasTransientsV1(root:string):Promise<string>{
 const directory=casTransientDirectoryV1(root);let names:string[];
 try{names=(await readdir(directory)).sort();}catch{return "";}
 const parts:string[]=[];
 for(const name of names)try{const info=await lstat(join(directory,name));parts.push(`${name}:${info.size}:${info.mtimeMs}`);}catch{}
 return parts.join("|");
}
