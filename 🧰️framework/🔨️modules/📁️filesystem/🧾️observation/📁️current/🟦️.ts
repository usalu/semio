import {lstat,opendir,readdir,readlink} from "node:fs/promises";
import {createHash} from "node:crypto";
import {join,resolve} from "node:path";
import {readPhysicalFileV1,observePhysicalFileV1,readBoundedRecordV1,type PhysicalFileClaimV1,type FileObservationControlV1} from "../🟦️.ts";
import {concurrentEditV1,retryOnConcurrentEditV1} from "../🔁️churn/🟦️.ts";
import {digestMemoV1,type DigestMemoV1,type FileIdentityV1} from "./🧠️memo/🟦️.ts";

const identityOf=(stat:Readonly<{dev:bigint;ino:bigint;size:bigint;mtimeNs:bigint;ctimeNs:bigint}>):FileIdentityV1=>[stat.dev,stat.ino,stat.size,stat.mtimeNs,stat.ctimeNs];

const absent=(error:unknown):boolean=>["ENOENT","ENOTDIR"].includes((error as {code?:string}|null)?.code??"");
const lstatBigV1=(path:string)=>lstat(path,{bigint:true});
/** 🪞️ Reads a path's identity; a path another process removed meanwhile is a concurrent edit, not an I/O failure. */
async function statConcurrentlyV1(path:string):Promise<Awaited<ReturnType<typeof lstatBigV1>>>{try{return await lstatBigV1(path);}catch(error){if(absent(error))throw concurrentEditV1("vanished",path,"Current physical file vanished");throw error;}}

/** 🧵️ Operations in flight at once under one current physical authority: enough to overlap descriptor round trips with hashing, few enough to hold at most this many chunk buffers. */
export const CURRENT_PHYSICAL_CONCURRENCY_V1=8;

/** 🪜️ Runs `run` over `items` with at most `limit` calls in flight and returns the results in item order.
 *
 * Items start in order. After the first failure no further item starts, the calls already in flight settle, and the first failure is thrown, so nothing runs on past a refusal.
 * @see ../../../🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🧪️tests/🟦️.ts
 */
export async function mapBoundedV1<T,R>(items:readonly T[],limit:number,run:(item:T,index:number)=>Promise<R>):Promise<R[]>{
 if(!Number.isSafeInteger(limit)||limit<1)throw Error("Positive concurrency limit required");
 const results=new Array<R>(items.length);let next=0,failed=false,failure:unknown;
 const worker=async():Promise<void>=>{while(!failed&&next<items.length){const index=next++;try{results[index]=await run(items[index]!,index);await Promise.resolve();}catch(error){if(!failed){failed=true;failure=error;}return;}}};
 await Promise.all(Array.from({length:Math.min(limit,items.length)},worker));
 if(failed)throw failure;
 return results;
}

/** 🗂️ Reads one named JSON record per child with bounded I/O, preserving directory order for every published partial snapshot. */
export async function readBoundedRecordSetV1<T>(directory:string,name:string,maximum:number,decode:(value:unknown)=>T|undefined,options:Readonly<{signal?:AbortSignal;physical?:boolean;publish?:(records:readonly T[])=>void}>={}):Promise<readonly T[]>{
 if(options.signal?.aborted)return [];
 const names=await readdir(directory).catch(()=>[] as string[]),observed=new Map<string,T>();
 names.sort();
 const snapshot=()=>names.flatMap(origin=>{const row=observed.get(origin);return row===undefined?[]:[row];});
 await mapBoundedV1(names,CURRENT_PHYSICAL_CONCURRENCY_V1,async origin=>{
  const record=await readBoundedRecordV1(join(directory,origin,name),maximum,options);
  if(record===undefined||options.signal?.aborted)return;
  let value:unknown;try{value=JSON.parse(record.text);}catch{return;}
  const decoded=decode(value);
  if(decoded===undefined)return;
  observed.set(origin,decoded);
  options.publish?.(snapshot());
 });
 return snapshot();
}

/** 🌲️ One exact physical child identity independent of compiler or application schemas. */
export type CurrentPhysicalEntryV1=Readonly<{path:string;kind:"file"|"directory"|"symlink"|"other";symlinkTarget:string|null}>;

/** 🚪️ Complete current-byte authority supplied by the physical owning composition. */
export interface CurrentPhysicalPortV1 {readonly control:FileObservationControlV1;read(path:string):Promise<string|Uint8Array|undefined>;digest(path:string):Promise<string|undefined>;measure(path:string):Promise<Readonly<{sha256:string;byteLength:number}>|undefined>;directoryEntries(path:string):Promise<readonly CurrentPhysicalEntryV1[]|undefined>;checkpoint():Promise<void>;recheck():Promise<void>;}

/** 🧮️ Body bytes one file custody read: a total and, per file, how often and how many bytes. In a build session every observed file is read exactly twice
 * (first observation and the final recheck) however many invocations name it, which is the hash-once proof.
 * @see ../../../🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🧪️tests/🟦️.ts */
export type CurrentPhysicalReadsV1=Readonly<{bytes:number;files:ReadonlyMap<string,Readonly<{reads:number;bytes:number}>>}>;

/** 🔐️ File claims shared by every owner of one build session: each file is hashed once while its identity (device, inode, size, modification and change time)
 * is unchanged, and rechecked once by {@link CurrentPhysicalFilesV1.recheck}, which refuses a vanished file or changed bytes and accepts a rewrite with identical bytes (a touch or an atomic same-content replace by a peer). */
export class CurrentPhysicalFilesV1 {
 readonly claims=new Map<string,PhysicalFileClaimV1>();readonly identities=new Map<string,readonly bigint[]>();readonly memo:DigestMemoV1|undefined;private bodyBytes=0;private readonly bodies=new Map<string,{reads:number;bytes:number}>();
 constructor(memo?:DigestMemoV1){this.memo=memo;}
 /** ➕️ Counts one completed body read. */
 counted(claim:PhysicalFileClaimV1):PhysicalFileClaimV1{const row=this.bodies.get(claim.path)??{reads:0,bytes:0};row.reads++;row.bytes+=claim.byteLength;this.bodies.set(claim.path,row);this.bodyBytes+=claim.byteLength;return claim;}
 /** 📖️ The body bytes read so far, in total and per file. */
 observedReads():CurrentPhysicalReadsV1{return Object.freeze({bytes:this.bodyBytes,files:new Map([...this.bodies].map(([path,row])=>[path,Object.freeze({...row})]))});}
 /** 🧊️ A custody holding only the claims of `paths`, sharing this custody's memo: what a session still verifies live after it sealed every other input, whose bytes the finished compilation already consumed. */
 subset(paths:ReadonlySet<string>):CurrentPhysicalFilesV1{const view=new CurrentPhysicalFilesV1(this.memo);for(const[path,claim]of this.claims){if(!paths.has(path))continue;const identity=this.identities.get(path);if(!identity)throw Error("Original compilation claim identity missing");view.claims.set(path,claim);view.identities.set(path,identity);}return view;}
 /** ✅️ Re-hashes every claimed file once, each under a fresh control from `control`, and refuses any byte or identity change. */
 async recheck(control:()=>FileObservationControlV1,maximumFileBytes?:number):Promise<void>{
  if(maximumFileBytes!==undefined&&(!Number.isSafeInteger(maximumFileBytes)||maximumFileBytes<0))throw Error("Finite per-file observation extent required");
  const claims=[...this.claims],totalBytes=claims.reduce((sum,[,claim])=>sum+claim.byteLength,0);let completed=0,bytes=0;
  const progress=()=>control().onProgress({phase:"recheck",bytes,totalBytes,work:completed,totalWork:claims.length});
  progress();
  await mapBoundedV1(claims,CURRENT_PHYSICAL_CONCURRENCY_V1,async([path,claim])=>{
   if(control().cancelled())throw Error("Current observation cancelled");
   const before=await lstat(path,{bigint:true}).catch(()=>undefined),identity=this.identities.get(path);
   if(!before||!identity)throw concurrentEditV1("vanished",path,"Current physical file vanished before transfer","snapshot");
   const remembered=this.memo?.lookup(path,identityOf(before));
   if(!(remembered&&identity.every((value,index)=>value===identityOf(before)[index])&&remembered.sha256===claim.sha256&&remembered.byteLength===claim.byteLength)){
    const current=this.counted(await retryOnConcurrentEditV1("read",()=>observePhysicalFileV1(path,{...control(),...maximumFileBytes===undefined?{}:{maxBytes:Math.min(control().maxBytes,maximumFileBytes)},onProgress:progress})));
    if(current.sha256!==claim.sha256||current.byteLength!==claim.byteLength)throw concurrentEditV1("bytes",path,"Current physical bytes changed before transfer","snapshot");
   }
   completed++;bytes+=claim.byteLength;progress();
  });
 }
}

/** 📁️ Owns cumulative asynchronous file and directory observations without retaining source bodies. File claims live in a {@link CurrentPhysicalFilesV1}
 * custody that several owners of one build session may share; a digest of an already claimed, identity-unchanged file is answered from the claim. Directory
 * rosters and absent paths are this owner's own structural observations. */
export class CurrentPhysicalOwnerV1 implements CurrentPhysicalPortV1 {
 private work=0;private bytes=0;private readonly directories=new Map<string,string>();private readonly missing=new Set<string>();
 private readonly root:string;readonly control:FileObservationControlV1;readonly custody:CurrentPhysicalFilesV1;
 constructor(root:string,control:FileObservationControlV1,custody:CurrentPhysicalFilesV1=new CurrentPhysicalFilesV1()){this.root=root;this.control=control;this.custody=custody;if(!control||![control.maxBytes,control.maxWork,control.chunkBytes].every(Number.isSafeInteger)||control.maxBytes<0||control.maxWork<1||control.chunkBytes<1||control.chunkBytes>1048576||typeof control.cancelled!=="function"||typeof control.remainingMs!=="function"||typeof control.onProgress!=="function")throw Error("Current physical authority refused");this.check();}
 private check():void{if(this.control.cancelled())throw Error("Current observation cancelled");const time=this.control.remainingMs();if(!Number.isFinite(time)||time<=0)throw Error("Current observation deadline");if(this.work>this.control.maxWork||this.bytes>this.control.maxBytes)throw Error("Current observation budget");}
 private admit(units:number,bytes=0):void{this.check();if(!Number.isSafeInteger(units)||units<0||!Number.isSafeInteger(bytes)||bytes<0)throw Error("Current observation budget: invalid demand");if(units>this.control.maxWork-this.work)throw Error(`Current observation budget: axis=work used=${this.work} requested=${units} bound=${this.control.maxWork}`);if(bytes>this.control.maxBytes-this.bytes)throw Error(`Current observation budget: axis=bytes used=${this.bytes} requested=${bytes} bound=${this.control.maxBytes}`);this.work+=units;this.bytes+=bytes;}
 private progress():void{this.control.onProgress({phase:"read",bytes:this.bytes,totalBytes:this.bytes,work:this.work});this.check();}
 async checkpoint():Promise<void>{this.admit(1);if(this.work%128===0){this.progress();await new Promise<void>(done=>setImmediate(done));this.check();}}
 private path(path:string):string{const value=resolve(this.root,path);if(value.length>256||value.includes("\0"))throw Error("Current physical path refused");return value;}
 private async kind(path:string):Promise<"file"|"directory"|undefined>{await this.checkpoint();try{const stat=await lstat(path);this.check();if(this.missing.has(path))throw concurrentEditV1("appeared",path,"Current physical absent input appeared","snapshot");return stat.isFile()&&!stat.isSymbolicLink()?"file":stat.isDirectory()&&!stat.isSymbolicLink()?"directory":undefined;}catch(error){this.check();if((error as {code?:string}).code==="ENOENT"|| (error as {code?:string}).code==="ENOTDIR"){if(!this.missing.has(path)){this.admit(1,64+path.length*2);this.missing.add(path);}return;}throw error;}}
 private observation():FileObservationControlV1{let work=0,bytes=0;return{maxBytes:this.control.maxBytes-this.bytes,maxWork:this.control.maxWork-this.work,chunkBytes:this.control.chunkBytes,cancelled:()=>this.control.cancelled(),remainingMs:()=>this.control.remainingMs(),onProgress:event=>{this.admit(event.work-work,event.bytes-bytes);work=event.work;bytes=event.bytes;this.progress();}};}
 private async file<T>(path:string,observe:(control:FileObservationControlV1)=>Promise<T>):Promise<Readonly<{value:T;identity:readonly bigint[]}>>{return retryOnConcurrentEditV1("read",async()=>{await this.checkpoint();const before=await statConcurrentlyV1(path);this.check();const identity=[before.dev,before.ino,before.size,before.mtimeNs,before.ctimeNs];if(!before.isFile()||before.isSymbolicLink())throw concurrentEditV1("identity",path,"Current physical identity changed");const value=await observe(this.observation());await this.checkpoint();const after=await statConcurrentlyV1(path);this.check();if(!after.isFile()||after.isSymbolicLink()||[after.dev,after.ino,after.size,after.mtimeNs,after.ctimeNs].some((value,index)=>value!==identity[index]))throw concurrentEditV1("identity",path,"Current physical identity changed during read");return{value,identity:Object.freeze(identity)};});}
 private commit(claim:PhysicalFileClaimV1,identity:readonly bigint[],read:boolean=true):void{if(read)this.custody.counted(claim);const previous=this.custody.claims.get(claim.path);if(previous&&(previous.sha256!==claim.sha256||previous.byteLength!==claim.byteLength))throw concurrentEditV1("bytes",claim.path,"Current physical bytes changed","snapshot");if(!this.custody.identities.has(claim.path))this.admit(1,80);if(!previous){this.admit(1,128+claim.path.length*2);this.custody.claims.set(claim.path,claim);}this.custody.identities.set(claim.path,identity);}
 private async claimed(path:string):Promise<PhysicalFileClaimV1|undefined>{const claim=this.custody.claims.get(path),identity=this.custody.identities.get(path);if(!claim||!identity)return;await this.checkpoint();const stat=await lstat(path,{bigint:true}).catch(()=>undefined);this.check();return stat&&stat.isFile()&&!stat.isSymbolicLink()&&[stat.dev,stat.ino,stat.size,stat.mtimeNs,stat.ctimeNs].every((value,index)=>value===identity[index])?claim:undefined;}
 /** 📄️ The body bytes this owner's file custody read so far, in total and per file. */
 observedReads():CurrentPhysicalReadsV1{return this.custody.observedReads();}
 async read(path:string):Promise<Uint8Array|undefined>{const absolute=this.path(path);if(await this.kind(absolute)!=="file")return;const {value:read,identity}=await this.file(absolute,control=>readPhysicalFileV1(absolute,control));this.check();this.commit(read.claim,identity);return read.bytes;}
 /** 📏️ A regular file's digest and byte length from one streamed read, answered from the session claim while the file's identity is unchanged; `undefined` for anything but a regular file. */
 async measure(path:string):Promise<Readonly<{sha256:string;byteLength:number}>|undefined>{const absolute=this.path(path),known=await this.claimed(absolute);if(known)return{sha256:known.sha256,byteLength:known.byteLength};if(await this.kind(absolute)!=="file")return;const claim=await this.hashed(absolute);return{sha256:claim.sha256,byteLength:claim.byteLength};}
 /** 🧠️ Hashes one regular file and commits its claim: answered from the memo of the custody while the identity is the remembered one, streamed otherwise and remembered when the file was quiet before the hash started. */
 private async hashed(absolute:string):Promise<PhysicalFileClaimV1>{
  const memo=this.custody.memo;if(memo){await this.checkpoint();const stat=await statConcurrentlyV1(absolute);this.check();const hit=stat.isFile()&&!stat.isSymbolicLink()?memo.lookup(absolute,identityOf(stat)):undefined;if(hit){const claim=Object.freeze({path:absolute,sha256:hit.sha256,byteLength:hit.byteLength});this.commit(claim,Object.freeze(identityOf(stat)),false);return claim;}}
  const startedMs=Date.now(),{value:claim,identity}=await this.file(absolute,control=>observePhysicalFileV1(absolute,control));this.check();this.commit(claim,identity);memo?.remember(absolute,identity as unknown as FileIdentityV1,claim,startedMs);return claim;
 }
 async digest(path:string):Promise<string|undefined>{const absolute=this.path(path),known=await this.claimed(absolute);if(known)return known.sha256;const kind=await this.kind(absolute);if(kind==="file")return(await this.hashed(absolute)).sha256;if(kind==="directory"){const entries=await this.directoryEntries(absolute);if(!entries)return;const source=JSON.stringify(entries.map(entry=>[entry.path.slice(absolute.length+1),entry.kind,entry.symlinkTarget]));this.admit(1,Buffer.byteLength(source));return createHash("sha256").update(source).digest("hex");}return;}
 private async enumerate(absolute:string):Promise<CurrentPhysicalEntryV1[]>{
  await this.checkpoint();const before=await statConcurrentlyV1(absolute);this.check();await this.checkpoint();const handle=await opendir(absolute,{bufferSize:1}),rows:CurrentPhysicalEntryV1[]=[];
  try{for(;;){await this.checkpoint();const entry=await handle.read();this.check();if(!entry)break;const child=join(absolute,entry.name);await this.checkpoint();const stat=await lstat(child).catch(error=>{throw absent(error)?concurrentEditV1("vanished",child,"Current directory entry vanished"):error;});this.check();let symlinkTarget:string|null=null;if(stat.isSymbolicLink()){await this.checkpoint();symlinkTarget=await readlink(child).catch(error=>{throw absent(error)?concurrentEditV1("vanished",child,"Current directory entry vanished"):error;});this.check();}this.admit(1,64+child.length*2+(symlinkTarget?.length??0)*2);rows.push({path:child,kind:stat.isSymbolicLink()?"symlink":stat.isDirectory()?"directory":stat.isFile()?"file":"other",symlinkTarget});}
   this.admit(1,rows.length*16);for(let width=1;width<rows.length;width*=2){const sorted:CurrentPhysicalEntryV1[]=[];for(let start=0;start<rows.length;start+=width*2){let left=start,right=Math.min(start+width,rows.length),middle=right,end=Math.min(start+width*2,rows.length);while(left<middle||right<end){await this.checkpoint();sorted.push(right>=end||left<middle&&Buffer.compare(Buffer.from(rows[left]!.path),Buffer.from(rows[right]!.path))<=0?rows[left++]!:rows[right++]!);}}for(let index=0;index<rows.length;index++){await this.checkpoint();rows[index]=sorted[index]!;}}
   await this.checkpoint();const after=await statConcurrentlyV1(absolute);this.check();if(!after.isDirectory()||before.dev!==after.dev||before.ino!==after.ino||before.mtimeNs!==after.mtimeNs||before.ctimeNs!==after.ctimeNs)throw concurrentEditV1("roster",absolute,"Current directory changed");return rows;
  }finally{await handle.close();}
 }
 /** 📂️ A directory's roster read as one stable listing (re-listed while another process edits it), refused when it differs from this owner's earlier listing of the same directory. */
 async directoryEntries(path:string):Promise<readonly CurrentPhysicalEntryV1[]|undefined>{
  const absolute=this.path(path);if(await this.kind(absolute)!=="directory")return;const rows=await retryOnConcurrentEditV1("read",()=>this.enumerate(absolute));
  const source=JSON.stringify(rows.map(entry=>[entry.path.slice(absolute.length+1),entry.kind,entry.symlinkTarget]));this.admit(1,Buffer.byteLength(source));const sha256=createHash("sha256").update(source).digest("hex"),previous=this.directories.get(absolute);if(previous&&previous!==sha256)throw concurrentEditV1("roster",absolute,"Current directory roster changed","snapshot");this.directories.set(absolute,sha256);return rows;
 }
 /** 📐️ Rechecks this owner's own structural observations: every directory roster and every absent path. */
 async recheckStructure(keep:(path:string)=>boolean=()=>true):Promise<void>{for(const path of this.directories.keys()){if(!keep(path))continue;await this.checkpoint();if(!await this.directoryEntries(path))throw concurrentEditV1("roster",path,"Current directory changed before transfer","snapshot");}for(const path of this.missing){if(!keep(path))continue;await this.checkpoint();try{await lstat(path);this.check();throw concurrentEditV1("appeared",path,"Current physical absent input appeared before transfer","snapshot");}catch(error){this.check();if((error as {code?:string}).code!=="ENOENT"&&(error as {code?:string}).code!=="ENOTDIR")throw error;}}this.progress();}
 /** 🔁️ Replays the original structural facts under one bounded continuation. */
 async recheckStructureContinuedV1(control:FileObservationControlV1,keep:(path:string)=>boolean=()=>true):Promise<void>{const next=new CurrentPhysicalOwnerV1(this.root,control,this.custody);for(const[path,hash]of this.directories)next.directories.set(path,hash);for(const path of this.missing)next.missing.add(path);await next.recheckStructure(keep);}
 /** 🔁️ Rechecks the exact file and structural claims under a fresh bounded continuation. */
 async recheckContinuedV1(control:FileObservationControlV1):Promise<void>{let bytes=control.maxBytes,work=control.maxWork;for(const claim of this.custody.claims.values()){if(!Number.isSafeInteger(claim.byteLength)||claim.byteLength<0||claim.byteLength>control.maxBytes||claim.byteLength>Number.MAX_SAFE_INTEGER-bytes||work===Number.MAX_SAFE_INTEGER)throw Error("Current observation budget: invalid retained file extent");bytes+=claim.byteLength;work++;}const next=new CurrentPhysicalOwnerV1(this.root,{...control,maxBytes:bytes,maxWork:work},this.custody);for(const[path,hash]of this.directories)next.directories.set(path,hash);for(const path of this.missing)next.missing.add(path);const observation=next.observation();await next.custody.recheck(()=>observation,control.maxBytes);await next.recheckStructure();}
 async recheck():Promise<void>{const observation=this.observation();await this.custody.recheck(()=>observation);await this.recheckStructure();}
}

/** 🗃️ The file custody of an owner whose digests are remembered in `directory` (shared by every owner of that directory in the process and kept for the next process), so a retried or restarted observation hashes only files whose identity changed. */
export function memoizedPhysicalFilesV1(directory:string):CurrentPhysicalFilesV1{return new CurrentPhysicalFilesV1(digestMemoV1(join(directory,"semio-digest-memo")));}
