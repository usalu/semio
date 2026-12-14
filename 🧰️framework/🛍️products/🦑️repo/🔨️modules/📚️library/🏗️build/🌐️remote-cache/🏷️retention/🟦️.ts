import {createHash} from "node:crypto";
import {mkdir,open,readdir,readFile,rename,unlink,writeFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import {requireSlotShapeV1,type DeclarationV1} from "../../🪢️slots/🟦️.ts";
import {parseRemoteCacheTreeV1,type RemoteCacheDigestV1} from "../🔬️action-result/🟦️.ts";

/** 🏷️ The retention sidecar of one server entry (`Meta` in the slot schema): its slot (a dedupe hint, never an authority), when it was stored or last claimed (server clock), the blobs it references and what it declared it was built from.
 * @see ../../🪢️slots/🧬️schema/🔣️.json */
export type RemoteCacheMetaV1=Readonly<{version:1;slot:string;storedAt:number;refs:readonly string[];declaration?:DeclarationV1}>;

/** 📁️ Where sidecars live below a store root: a dot directory, so the entry scan never sees them. */
export const REMOTE_CACHE_META_DIRECTORY_V1=".meta";

const META=/^[0-9a-f]{64}$/u;

/** 🧭️ The sidecar path of an entry given its slash-separated key below the root (`<namespace>/<kind>/<first two characters>/<name>`). */
export const remoteCacheMetaPathV1=(root:string,relative:string):string=>join(root,REMOTE_CACHE_META_DIRECTORY_V1,...relative.split("/"))+".json";

const valid=(value:unknown):value is RemoteCacheMetaV1=>{
 try{requireSlotShapeV1("Meta",value,"meta");return true;}catch{return false;}
};

/** ✍️ Publishes a sidecar atomically: written beside the staging area and renamed into place, so a reader sees the old or the new document, never a part of one; the entry must be in place first, so a crash leaves a value without a sidecar (kept by the age and size rules) and never a sidecar that condemns a value. */
export async function writeRemoteCacheMetaV1(root:string,staging:string,relative:string,meta:RemoteCacheMetaV1):Promise<void>{
 const target=remoteCacheMetaPathV1(root,relative),temporary=join(staging,`meta-${process.pid}-${Math.random().toString(36).slice(2)}`);
 await mkdir(dirname(target),{recursive:true});await writeFile(temporary,JSON.stringify(meta));
 try{await rename(temporary,target);}catch(error){await unlink(temporary).catch(()=>undefined);throw error;}
}


const POOL_MAXIMUM_V1=500000,shared=new WeakSet<object>();
let words=new Map<string,string>(),olderWords=new Map<string,string>(),rows=new Map<string,Map<string,object>>(),olderRows=new Map<string,Map<string,object>>(),rowCount=0;
const pooled=(text:string):string=>{let held=words.get(text);if(held===undefined){held=olderWords.get(text)??text;if(words.size>=POOL_MAXIMUM_V1){olderWords=words;words=new Map();}words.set(held,held);}return held;};
const pooledRow=(row:Readonly<Record<string,unknown>>):object=>{
 const names=Object.keys(row);if(names.length!==2||typeof row[names[0]!]!=="string"||typeof row[names[1]!]!=="string")return Object.fromEntries(Object.entries(row).map(([name,value])=>[name,typeof value==="string"?pooled(value):value]));
 const first=pooled(row[names[0]!] as string),second=pooled(row[names[1]!] as string),group=names[0]+"\0"+names[1];
 let table=rows.get(group);if(table===undefined){table=olderRows.get(group)??new Map();rows.set(group,table);}
 let nested=table.get(first)as Map<string,object>|undefined;if(nested===undefined){nested=new Map();table.set(first,nested as never);}
 let held=nested.get(second);if(held===undefined){held=Object.freeze({[names[0]!]:first,[names[1]!]:second});nested.set(second,held);if(++rowCount>=POOL_MAXIMUM_V1){olderRows=rows;rows=new Map();rowCount=0;}}
 return held;
};

/** 🪢️ Gives a sidecar the strings and rows that all units of a build share: the toolchain, the path and the content hash of every source and extern a declaration names are the same text in thousands of sidecars, a source row (path and hash) is the same object, and the blobs a sidecar references are the strings of the others that produced or consumed them; the interning is bounded by two generations of 500 000 entries (a full generation is dropped when the next one fills, never the whole pool at once), so the sharing survives an index of 400 000 sidecars. One parsed sidecar costs about 5.8 KB of heap unshared, 3.4 KB with the strings alone shared.
 * @see ./🧪️sharing/🟦️.ts */
export function shareRemoteCacheMetaStringsV1(meta:RemoteCacheMetaV1):RemoteCacheMetaV1{
 if(shared.has(meta))return meta;
 if(meta.declaration===undefined&&meta.refs.length===0){shared.add(meta);return meta;}
 const declaration=meta.declaration as (Record<string,unknown>&{toolchain?:unknown;sources?:unknown;externs?:unknown;units?:unknown;self?:unknown})|undefined;
 const lists=(list:unknown):unknown=>Array.isArray(list)?list.map(row=>typeof row==="string"?pooled(row):row!==null&&typeof row==="object"?pooledRow(row as Record<string,unknown>):row):list;
 const made:RemoteCacheMetaV1={...meta,slot:pooled(meta.slot),refs:meta.refs.map(pooled),...declaration===undefined?{}:{declaration:{...declaration,...typeof declaration.toolchain==="string"?{toolchain:pooled(declaration.toolchain)}:{},...typeof declaration.self==="string"?{self:pooled(declaration.self)}:{},...declaration.sources===undefined?{}:{sources:lists(declaration.sources)},...declaration.externs===undefined?{}:{externs:lists(declaration.externs)},...declaration.units===undefined?{}:{units:lists(declaration.units)}} as never}};
 shared.add(made);return made;
}

/** 📖️ Reads one sidecar; a missing or malformed one reads as `undefined` (a malformed one is removed, so the entry falls back to the age and size rules). */
export async function readRemoteCacheMetaV1(root:string,relative:string):Promise<RemoteCacheMetaV1|undefined>{
 const path=remoteCacheMetaPathV1(root,relative);let text;try{text=await readFile(path,"utf8");}catch{return undefined;}
 try{const value=JSON.parse(text);if(valid(value))return value;}catch{}
 await unlink(path).catch(()=>undefined);return undefined;
}

/** 🗑️ Removes one sidecar; a missing one is not an error. */
export async function removeRemoteCacheMetaV1(root:string,relative:string):Promise<void>{
 try{await unlink(remoteCacheMetaPathV1(root,relative));}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}
}

/** 🚶️ Walks every sidecar below a root and hands each to `visit` as it is read, keyed by the entry key (nothing is collected); names that are not sidecars and malformed documents are skipped, and sidecars whose entry is not in `present` are removed (a crash between the removal of an entry and its sidecar leaves exactly that); a sidecar `fresh` names (one the caller holds already) is visited without being read, as `undefined`. */
export async function walkRemoteCacheMetaV1(root:string,present:Readonly<{has(relative:string):boolean}>,visit:(relative:string,meta:RemoteCacheMetaV1|undefined)=>void,signal?:AbortSignal,width:number=64,fresh?:(relative:string)=>boolean):Promise<void>{
 const base=join(root,REMOTE_CACHE_META_DIRECTORY_V1);
 const walk=async(directory:string,depth:number,prefix:readonly string[]):Promise<void>=>{
  signal?.throwIfAborted();let rows;try{rows=await readdir(directory,{withFileTypes:true});}catch{return;}
  const files:{relative:string;name:string}[]=[];
  for(const row of rows){
   if(depth<3){if(row.isDirectory())await walk(join(directory,row.name),depth+1,[...prefix,row.name]);continue;}
   if(!row.isFile()||!row.name.endsWith(".json"))continue;
   files.push({relative:[...prefix,row.name.slice(0,-5)].join("/"),name:row.name});
  }
  for(let at=0;at<files.length;at+=width){if(at>0&&width<=16)await new Promise<void>(done=>{setImmediate(done);});await Promise.all(files.slice(at,at+width).map(async({relative,name})=>{
   if(!present.has(relative)){await unlink(join(directory,name)).catch(()=>undefined);return;}
   if(fresh?.(relative)===true){visit(relative,undefined);return;}
   const meta=await readRemoteCacheMetaV1(root,relative);if(meta)visit(relative,meta);
  }));}
 };
 await walk(base,0,[]);
}

/** 🗺️ Reads every sidecar below a root like {@link walkRemoteCacheMetaV1} into one map by entry key, each with the strings it shares with the others (what a collector from outside works on). */
export async function scanRemoteCacheMetaV1(root:string,present:Readonly<{has(relative:string):boolean}>,signal?:AbortSignal,width:number=64):Promise<Map<string,RemoteCacheMetaV1>>{
 const found=new Map<string,RemoteCacheMetaV1>();
 await walkRemoteCacheMetaV1(root,present,(relative,meta)=>{if(meta)found.set(relative,shareRemoteCacheMetaStringsV1(meta));},signal,width);return found;
}

/** 📏️ Reads one addressed tree within the same byte ceiling as server validation. */
export async function readRemoteCacheTreeBytesV1(path:string,size:number):Promise<Uint8Array|undefined>{
 if(!Number.isSafeInteger(size)||size<1||size>16*1048576)return undefined;
 const file=await open(path,"r").catch(()=>undefined);if(!file)return undefined;
 try{
  const stat=await file.stat();if(!stat.isFile()||stat.size!==size)return undefined;
  const bytes=Buffer.allocUnsafe(size);let at=0;
  while(at<size){const{bytesRead}=await file.read(bytes,at,size-at,at);if(bytesRead===0)return undefined;at+=bytesRead;}
  return bytes;
 }catch{return undefined;}finally{await file.close();}
}

/** 🔗️ Keeps the file digests inside every output Tree alongside its own CAS digest. */
export async function readRemoteCacheReferencesV1(path:string,kind:"ac"|"cas"|"nx",parse:(bytes:Uint8Array)=>Readonly<{references:readonly {hash:string}[];trees:readonly RemoteCacheDigestV1[]}>,readTree?:(tree:RemoteCacheDigestV1)=>Promise<Uint8Array|undefined>):Promise<readonly string[]>{
 if(kind==="cas")return [];
 let bytes;try{bytes=await readFile(path);}catch{return [];}
 if(kind==="nx"){try{const row=JSON.parse(new TextDecoder().decode(bytes)) as {hash?:unknown};return typeof row.hash==="string"&&META.test(row.hash)?[row.hash]:[];}catch{return [];}}
 let parsed;try{parsed=parse(bytes);}catch{return [];}
 return expandRemoteCacheReferencesV1(path,parsed,readTree);
}

/** 🌳️ The digests an action result names, with the file digests inside each of its output Trees (the part of {@link readRemoteCacheReferencesV1} after the read, so a caller that parsed the result already needs no second read of it). */
export async function expandRemoteCacheReferencesV1(path:string,parsed:Readonly<{references:readonly {hash:string}[];trees:readonly RemoteCacheDigestV1[]}>,readTree?:(tree:RemoteCacheDigestV1)=>Promise<Uint8Array|undefined>):Promise<readonly string[]>{
 const refs=new Set([...parsed.references,...parsed.trees].map(row=>row.hash)),namespace=dirname(dirname(dirname(path)));
 for(const tree of parsed.trees){
  try{
   const data=await readTree?.(tree)??await readRemoteCacheTreeBytesV1(join(namespace,"cas",tree.hash.slice(0,2),tree.hash),tree.size);
   if(data&&data.length===tree.size&&createHash("sha256").update(data).digest("hex")===tree.hash)for(const leaf of parseRemoteCacheTreeV1(data))refs.add(leaf.hash);
  }catch{}
 }
 return [...refs];
}

/** 🔍️ Audits a store directory against the keys the current worktree state needs: an entry with a sidecar that is not among them and was not stored within the grace is stray. An empty `stray` list means the store holds the synchronized state (plus what the grace keeps) only; entries without a sidecar are counted, not judged. The current keys come from outside (for Nx the task hashes of the worktree), so this is an oracle that does not use the staleness rule. */
export async function auditRemoteCacheDirectoryV1(root:string,currentKeys:ReadonlySet<string>,options:Readonly<{graceMilliseconds:number;now?:number;signal?:AbortSignal}>):Promise<Readonly<{version:1;cache:string;current:number;grace:number;stray:readonly string[];unslotted:number}>>{
 const {scanRemoteCacheDirectoryV1}=await import("../🧹️collector/🟦️.ts"),index=await scanRemoteCacheDirectoryV1(root,options.signal?{signal:options.signal}:{}),metas=await scanRemoteCacheMetaV1(root,index,options.signal),now=options.now??Date.now();
 let current=0,grace=0,unslotted=0;const stray:string[]=[];
 for(const[key]of index){
  const meta=metas.get(key),name=key.split("/").pop()!;
  if(meta===undefined){unslotted++;continue;}
  if(currentKeys.has(name))current++;
  else if(now-meta.storedAt<options.graceMilliseconds)grace++;
  else stray.push(key);
 }
 return Object.freeze({version:1,cache:root,current,grace,stray:Object.freeze(stray.sort()),unslotted});
}
