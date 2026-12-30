import {createHash,randomUUID} from "node:crypto";
import {constants} from "node:fs";
import {observeCasVolumeV1,casVolumeTextV1} from "../🧊️volume/🟦️.ts";
import {chmod,copyFile,link,lstat,mkdir,open,readFile,rename,rm,unlink} from "node:fs/promises";
import {homedir} from "node:os";
import {dirname,join} from "node:path";
import {countEventBatchedV1} from "../../📈️counter-ledger/🟦️.ts";
import {appendCasAccessV1} from "../📒️ledger/🟦️.ts";
import {createCasTouchThrottleV1} from "./✋️throttle/🟦️.ts";
import {requireCasWholeV1,writeCasChunkV1} from "./✍️write/🟦️.ts";
import {createPlainCasTargetsV1,type CasTargetsV1} from "./🗜️compressed/🟦️.ts";
import {casSpaceOfFileV1} from "../📏️space/🟦️.ts";
import {createCasGuardV1,type CasGuardPortsV1,type CasGuardV1} from "../🚦️guard/🟦️.ts";
import type {CasSlicerV1} from "../⏳️slices/🟦️.ts";
import {casPackedPathV1,casPackedSizeV1,casStoredV1,inflateCasFileV1,readCasPackedV1} from "../🗜️packed/🟦️.ts";
import {leaseCasTransientV1,pinCasV1,releaseCasPinsV1,releaseCasTransientV1} from "../📌️pins/🟦️.ts";
import {CAS_POLICY_V1,requireCasPolicyV1,type CasPolicyV1} from "../🧬️schema/🟦️.ts";
import {casRootV1} from "../📍️root/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

/** 🧾️ A content address: lowercase sha256 hex and the byte length. */
export type CasDigestV1=Readonly<{hash:string;size:number}>;
/** 🔗️ How `link` materialised an object at its destination. */
export type CasLinkModeV1="reflink"|"hardlink"|"copy";
/** 📥️ The accepted sources of `put`. */
export type CasSourceV1=Uint8Array|AsyncIterable<Uint8Array>|Iterable<Uint8Array>;
/** 🗄️ The host-wide content-addressed store: `put`, `get`, `has`, `link`, `touch`, pins and adoption of existing files. */
export type CasStoreV1=Readonly<{
 root:string;policy:CasPolicyV1;
 put(source:CasSourceV1,signal?:AbortSignal):Promise<CasDigestV1>;
 putChecked(source:CasSourceV1,expect:CasExpectationV1,signal?:AbortSignal):Promise<CasPutOutcomeV1>;
 get(hash:string):Promise<Readonly<{path:string;size:number}>|undefined>;
 open(hash:string):Promise<CasOpenedV1|undefined>;
 read(hash:string):Promise<Uint8Array|undefined>;
 has(hashes:readonly string[]):Promise<boolean[]>;
 link(hash:string,destination:string,mode?:CasLinkModeV1|"auto"):Promise<CasLinkModeV1|undefined>;
 touch(hash:string):Promise<void>;
 adopt(path:string,signal?:AbortSignal):Promise<CasDigestV1>;
 pin(holder:string,hashes:readonly string[],ttlMs?:number,slicer?:CasSlicerV1):Promise<void>;
 lease(hashes:readonly string[],ttlMs?:number,action?:string):Promise<void>;
 releaseLease(hashes:readonly string[],action?:string):Promise<void>;
 release(holder:string):Promise<void>;
 objectPath(hash:string):string;
}>;
/** 📂️ An object as it lies in the store, without unpacking it: the file and the size of the content; a `packed` file is read with {@link inflateCasFileV1}. */
export type CasOpenedV1=Readonly<{path:string;size:number;packed:boolean}>;
/** 🛂️ What a checked put demands of the stream before the object is published: its digest, its exact length, a length bound. */
export type CasExpectationV1=Readonly<{hash?:string;size?:number;maxBytes?:number;transient?:boolean}>;
/** 🛂️ How a checked put ended; nothing is published unless it is `created` or `exists`. */
export type CasPutOutcomeV1=Readonly<{outcome:"created"|"exists"|"too-large"|"length-mismatch"|"digest-mismatch"|"aborted";digest?:CasDigestV1}>;
/** 🧰️ Ports of a store: clock (tests), process id and writer identity, the admission guard (by default the guard of the root, which keeps the cap and the partition watermarks before a write adds to the disk) and `offload` (runs every collection of the host store in a maintenance child instead of this process) and `refuseOverCap`: a store of a cache server refuses a write that stays over the cap after a bounded synchronous collection (its callers carry on without the cache), every other store admits it. `targets` decides in which form an offered object is written (by default plain). */
export type CasStoreOptionsV1=Readonly<{root?:string;policy?:CasPolicyV1;now?():number;pid?:number;writer?:string;guard?:CasGuardV1;refuseOverCap?:boolean;evicting?(line:string):void;offload?:NonNullable<CasGuardPortsV1["offload"]>;targets?:Promise<CasTargetsV1>}>;

const HASH=/^[0-9a-f]{64}$/u;
const sha=(hash:string):void=>{if(!HASH.test(hash))throw refuseBuildV1("invalid","cas.valid-sha256-digest-required");};

export {casRootV1};

/** 📍️ The path of an object below a root: `o/<prefix>/<rest>`. */
export const casObjectPathV1=(root:string,hash:string,fanOut:number=CAS_POLICY_V1.fanOutHexLength):string=>join(root,"v1","o",hash.slice(0,fanOut),hash.slice(fanOut));

/** 📈️ The directory of the event counters of a store (`localHit`, `localMiss`: one byte per `get`, `read` or `link` that found or missed its object, so the size of the file is the count, see `📈️counter-ledger`); one root serves every process of the machine, so the counts are the machine's.
 * @see ../../📈️counter-ledger/🟦️.ts */
export const casCounterDirectoryV1=(root:string):string=>join(root,"v1","counters");

/** 📊️ Where the census of a store lives (`bytes` and `objects` of the whole store, rewritten by every collector scan): the cheap way to read how large the store is, without walking it. */
export const casCensusPathV1=(root:string):string=>join(root,"v1","census.json");

/** 🗄️ Opens a store; no state is held beyond the throttle of access events, so any number of processes and workspaces share one root. An offered object whose digest and size are known and that lies here whole is not written again: a hard link holds it while the offered bytes are only checked, and takes its place back if it left meanwhile. An object of another size than its content is damaged and gives way to the offered one. */
export function createCasStoreV1(options:CasStoreOptionsV1={}):CasStoreV1{
 const root=options.root??casRootV1();
 if(observeCasVolumeV1(root).root==="other")throw Error(casVolumeTextV1("unsafe-root",{root}));
 const policy=requireCasPolicyV1(options.policy??CAS_POLICY_V1),now=options.now??Date.now,pid=options.pid??process.pid,writer=options.writer??`${pid}-${randomUUID().slice(0,8)}`;
 const guard=options.guard??createCasGuardV1({root,policy,now,...options.refuseOverCap?{refuseOverCap:true}:{},...options.evicting?{evicting:options.evicting}:{},...options.offload?{offload:options.offload}:{}});
 const fan=policy.fanOutHexLength,objectPath=(hash:string):string=>casObjectPathV1(root,hash,fan),shard=(hash:string):string=>hash.slice(0,fan),throttle=createCasTouchThrottleV1(policy.touchGranularityMs),counted=casCounterDirectoryV1(root),hit=():void=>countEventBatchedV1(counted,"localHit",Date.now,2000),miss=():void=>countEventBatchedV1(counted,"localMiss",Date.now,2000);
 const touch=async(hash:string):Promise<void>=>{
  const at=now();if(!throttle.admit(hash,at))return;
  try{await appendCasAccessV1(root,shard(hash),writer,hash,at);}catch(error){if(!["ENOSPC","EDQUOT"].includes((error as NodeJS.ErrnoException).code??""))throw error;}
 };
 const exists=(path:string):Promise<boolean>=>lstat(path).then(()=>true,()=>false);
 const staged=async(label:string):Promise<string>=>{const directory=join(root,"v1","t");await mkdir(directory,{recursive:true});return join(directory,`${writer}-${label}${randomUUID().slice(0,12)}`);};
 const unpacking=new Map<string,Promise<number|undefined>>();
 const unpack=async(hash:string,signal?:AbortSignal):Promise<number|undefined>=>{
  const target=objectPath(hash),packed=casPackedPathV1(target),size=await casPackedSizeV1(packed);if(size===undefined)return undefined;
  await guard.admit(size,signal);const temporary=await staged("u");
  try{
   const handle=await open(temporary,"wx",0o600),digest=createHash("sha256");
   try{for await(const chunk of inflateCasFileV1(packed)){signal?.throwIfAborted();digest.update(chunk);await writeCasChunkV1(handle,chunk,signal);}}finally{await handle.close();}
   if(digest.digest("hex")!==hash){await unlink(packed).catch(()=>undefined);await unlink(temporary).catch(()=>undefined);return undefined;}
   await requireCasWholeV1(temporary,size);await place(temporary,hash);guard.account(await casSpaceOfFileV1(target,size));return size;
  }catch(error){await unlink(temporary).catch(()=>undefined);if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;guard.relieve(error);throw error;}
 };
 const raw=async(hash:string,signal?:AbortSignal):Promise<number|undefined>=>{
  const found=await casStoredV1(objectPath(hash));if(found===undefined)return undefined;if(!found.packed)return found.size;
  let running=unpacking.get(hash);if(running===undefined){running=unpack(hash,signal).finally(()=>unpacking.delete(hash));unpacking.set(hash,running);}
  return running;
 };
 const place=async(temporary:string,hash:string):Promise<void>=>{
  const target=objectPath(hash);await mkdir(dirname(target),{recursive:true});
  if(await exists(target)){await unlink(temporary).catch(()=>undefined);return;}
  try{await rename(temporary,target);}catch(error){if(await exists(target)){await unlink(temporary).catch(()=>undefined);return;}throw error;}
  await chmod(target,0o444).catch(()=>undefined);
 };

 const holds=(path:string,size:number):Promise<boolean>=>lstat(path).then(info=>info.isFile()&&info.size===size,()=>false);
 const heldAt=async(temporary:string,expect:CasExpectationV1):Promise<boolean>=>{
  if(expect.hash===undefined||expect.size===undefined||!HASH.test(expect.hash))return false;
  try{await link(objectPath(expect.hash),temporary);}catch{return false;}
  if(await holds(temporary,expect.size))return true;
  await unlink(temporary).catch(()=>undefined);return false;
 };

 const targets=options.targets??Promise.resolve(createPlainCasTargetsV1());
 const ingest=async(source:CasSourceV1,expect:CasExpectationV1,signal?:AbortSignal):Promise<CasPutOutcomeV1>=>{
  const directory=join(root,"v1","t");await mkdir(directory,{recursive:true});
  const temporary=join(directory,`${writer}-${randomUUID().slice(0,12)}`),hash=createHash("sha256");let size=0,outcome:CasPutOutcomeV1["outcome"]|undefined,unwritten=false;
  const present=await heldAt(temporary,expect),all=await targets,declared=expect.size??0;let admitted=present?0:all.expected(declared);
  try{await guard.admit(admitted,signal,expect.transient===true);}catch(error){if(present)await unlink(temporary).catch(()=>undefined);throw error;}
  const file=present?undefined:await all.open(temporary,expect.size),drop=async():Promise<void>=>{await file?.discard();await unlink(temporary).catch(()=>undefined);};
  try{
   const chunks:AsyncIterable<Uint8Array>|Iterable<Uint8Array>=source instanceof Uint8Array?[source]:source;
   try{
    for await(const chunk of chunks){
     signal?.throwIfAborted();size+=chunk.byteLength;
     if(expect.maxBytes!==undefined&&size>expect.maxBytes){outcome="too-large";break;}
     hash.update(chunk);if(file===undefined)continue;
     try{
      await file.write(chunk,signal);
      if(admitted<declared&&file.taken()>admitted){admitted=declared;await guard.admit(Math.max(0,declared-file.taken()),signal,expect.transient===true);}
     }catch(error){unwritten=true;throw error;}
    }
   }catch(error){if(unwritten||(error as NodeJS.ErrnoException).syscall!==undefined||signal?.aborted)throw error;outcome="aborted";}
  }catch(error){await drop();guard.relieve(error);throw error;}
  const digest=hash.digest("hex");
  if(!outcome&&expect.size!==undefined&&size!==expect.size)outcome="length-mismatch";
  if(!outcome&&expect.hash!==undefined&&digest!==expect.hash)outcome="digest-mismatch";
  if(outcome){await drop();return{outcome};}
  const target=objectPath(digest),existed=await holds(target,size);
  if(existed)await drop();
  else{
   try{await file?.close(()=>digest);await requireCasWholeV1(temporary,size);}catch(error){await drop();guard.relieve(error);throw error;}
   await mkdir(dirname(target),{recursive:true});await rename(temporary,target);await chmod(target,0o444).catch(()=>undefined);guard.account(await casSpaceOfFileV1(target,size));
  }
  await touch(digest);
  return{outcome:existed?"exists":"created",digest:Object.freeze({hash:digest,size})};
 };
 const store:CasStoreV1={
  root,policy,objectPath,
  async put(source,signal){
   const result=await ingest(source,{},signal);
   if(!result.digest)throw refuseBuildV1("failed","cas.cache-store-write-failed",{outcome:String(result.outcome)});
   return result.digest;
  },
  putChecked:(source,expect,signal)=>ingest(source,expect,signal),
  async get(hash){
   sha(hash);
   const size=await raw(hash);if(size===undefined){miss();return undefined;}
   await touch(hash);hit();return{path:objectPath(hash),size};
  },
  async open(hash){
   sha(hash);
   const found=await casStoredV1(objectPath(hash)),size=found===undefined?undefined:found.packed?await casPackedSizeV1(found.path):found.size;
   if(found===undefined||size===undefined){miss();return undefined;}
   await touch(hash);hit();return{path:found.path,size,packed:found.packed};
  },
  async read(hash){
   sha(hash);
   try{const found=await casStoredV1(objectPath(hash));if(found===undefined){miss();return undefined;}const bytes=found.packed?await readCasPackedV1(found.path):await readFile(found.path);await touch(hash);hit();return bytes;}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT"){miss();return undefined;}throw error;}
  },
  async has(hashes){for(const hash of hashes)sha(hash);return Promise.all(hashes.map(async hash=>await casStoredV1(objectPath(hash))!==undefined));},
  async link(hash,destination,mode="auto"){
   sha(hash);const source=objectPath(hash);if(await raw(hash)===undefined){miss();return undefined;}
   await mkdir(dirname(destination),{recursive:true});await rm(destination,{force:true});
   const order:CasLinkModeV1[]=mode==="auto"?["reflink","copy"]:[mode];
   for(const attempt of order){
    try{
     if(attempt==="reflink")await copyFile(source,destination,constants.COPYFILE_FICLONE_FORCE);
     else if(attempt==="hardlink")await link(source,destination);
     else await copyFile(source,destination);
     await touch(hash);hit();return attempt;
    }catch(error){await rm(destination,{force:true}).catch(()=>undefined);if(attempt===order.at(-1))throw error;}
   }
   return undefined;
  },
  touch,
  async adopt(path,signal){
   const handle=await open(path,"r"),hash=createHash("sha256");let size=0;
   try{const buffer=Buffer.allocUnsafe(1<<20);for(;;){signal?.throwIfAborted();const{bytesRead}=await handle.read(buffer,0,buffer.length,null);if(!bytesRead)break;hash.update(buffer.subarray(0,bytesRead));size+=bytesRead;}}finally{await handle.close();}
   const digest=hash.digest("hex"),target=objectPath(digest);
   if(!await exists(target)){
    await guard.admit(size,signal);
    const directory=join(root,"v1","t");await mkdir(directory,{recursive:true});
    const temporary=join(directory,`${writer}-${randomUUID().slice(0,12)}`);
    try{await copyFile(path,temporary,constants.COPYFILE_FICLONE);await requireCasWholeV1(temporary,size);}catch(error){await unlink(temporary).catch(()=>undefined);guard.relieve(error);throw error;}
    await place(temporary,digest);guard.account(await casSpaceOfFileV1(target,size));
   }
   await touch(digest);return Object.freeze({hash:digest,size});
  },
  pin:(holder,hashes,ttlMs=policy.leaseMaxMs,slicer)=>pinCasV1(root,policy,holder,hashes,ttlMs,now(),pid,slicer),
  release:holder=>releaseCasPinsV1(root,holder),
  lease:(hashes,ttlMs,action)=>leaseCasTransientV1(root,policy,writer.replace(/[^A-Za-z0-9._-]/gu,"-").slice(0,96),hashes,now(),ttlMs,action),
  releaseLease:(hashes,action)=>releaseCasTransientV1(root,policy,writer.replace(/[^A-Za-z0-9._-]/gu,"-").slice(0,96),hashes,now(),action),
 };
 return Object.freeze(store);
}
