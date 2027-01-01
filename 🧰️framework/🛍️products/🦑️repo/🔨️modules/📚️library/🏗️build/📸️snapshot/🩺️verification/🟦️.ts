import {createHash} from "node:crypto";
import {createReadStream,lstatSync,readdirSync} from "node:fs";
import {join} from "node:path";
import {snapshotEntryMaterializedV1} from "../📋️inventory/🟦️.ts";

/** 🧾️ The entries of a manifest by path: the fingerprint of the source, and its content's digest or `link:` target. */
export type VerifiedEntriesV1=Record<string,readonly [fingerprint:string,digest:string|null]>;

/** 🔌️ Bounded access to capture verification rows and their recorded write times. */
export type SnapshotVerificationPortV1=Readonly<{has:(path:string)=>boolean;paths:()=>Iterable<string>;get:(path:string)=>readonly [fingerprint:string,digest:string|null]|undefined;writtenMtime:(path:string)=>string|undefined;forget:(path:string)=>void}>;

/** 🗂️ Adapts the owned in-memory capture rows without copying their keys. */
export function snapshotVerificationEntriesPortV1(entries:VerifiedEntriesV1,written?:ReadonlyMap<string,string>):SnapshotVerificationPortV1{
 return {has:path=>Object.hasOwn(entries,path),*paths(){for(const path in entries)if(Object.hasOwn(entries,path))yield path;},get:path=>Object.hasOwn(entries,path)?entries[path]:undefined,writtenMtime:path=>written?.get(path),forget:path=>{delete entries[path];}};
}

/** 🩺️ Verifies a snapshot tree against the entries somebody kept of it, so that nothing is trusted: a file the entries do not name is removed; an entry whose file is missing or differs in size, kind or execute bit is forgotten with its file, and where the modification time differs too the content is hashed (a copy need not keep the time of its source; `written` names the time each copy was left with, where somebody noted it). What stays may be compared with the live tree like the entries of a sealed manifest. `remove` takes one path out of the snapshot; the caller passes it, so this module asks nothing of the module of the snapshot itself.
 * @see ../⏩️advance/🧪️tests/🔪️interrupted-verification/🟦️.ts */
export async function snapshotVerifyTreeV1(directory:string,entries:SnapshotVerificationPortV1,remove:(directory:string,path:string)=>void,signal?:AbortSignal):Promise<void>{
 signal?.throwIfAborted();
 let seen=0;
 const breathe=async()=>{await new Promise<void>(done=>setImmediate(done));signal?.throwIfAborted();};
 const folders=[""];
 while(folders.length){
  const folder=folders.pop()!;
  for(const found of readdirSync(join(directory,folder),{withFileTypes:true})){
   const path=folder===""?found.name:folder+"/"+found.name;
   if(found.isDirectory())folders.push(path);else if(!entries.has(path))remove(directory,path);
   if(++seen%2048===0)await breathe();
  }
 }
 for(const path of entries.paths()){
  if(++seen%2048===0)await breathe();
  const entry=entries.get(path)!,file=join(directory,path),info=lstatSync(file,{bigint:true,throwIfNoEntry:false});
  if(info!==undefined&&snapshotEntryMaterializedV1(directory,path,entry)){
   if(info.isSymbolicLink()||String(info.mtimeNs)===(entries.writtenMtime(path)??entry[0].split(":",2)[1]))continue;
   if(entry[1]!==null&&await matchesDigest(file,entry[1],signal))continue;
  }
  entries.forget(path);
  if(info!==undefined&&!info.isDirectory())remove(directory,path);
 }
 signal?.throwIfAborted();
}

async function matchesDigest(file:string,expected:string,signal?:AbortSignal):Promise<boolean>{
 const hash=createHash("sha256");
 for await(const chunk of createReadStream(file,{signal}))hash.update(chunk);
 signal?.throwIfAborted();
 return hash.digest("hex")===expected;
}
