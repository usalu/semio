import {createHash} from "node:crypto";
import {lstatSync,readdirSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {snapshotEntryMaterializedV1} from "../📋️inventory/🟦️.ts";

/** 🧾️ The entries of a manifest by path: the fingerprint of the source, and its content's digest or `link:` target. */
export type VerifiedEntriesV1=Record<string,readonly [fingerprint:string,digest:string|null]>;

/** 🩺️ Verifies a snapshot tree against the entries somebody kept of it, so that nothing is trusted: a file the entries do not name is removed; an entry whose file is missing or differs in size, kind or execute bit is forgotten with its file, and where the modification time differs too the content is hashed (a copy need not keep the time of its source; `written` names the time each copy was left with, where somebody noted it). What stays may be compared with the live tree like the entries of a sealed manifest. `remove` takes one path out of the snapshot; the caller passes it, so this module asks nothing of the module of the snapshot itself.
 * @see ../⏩️advance/🧪️tests/🔪️interrupted-verification/🟦️.ts */
export async function snapshotVerifyTreeV1(directory:string,entries:VerifiedEntriesV1,remove:(directory:string,path:string)=>void,signal?:AbortSignal,written?:ReadonlyMap<string,string>):Promise<void>{
 let seen=0;
 const breathe=async()=>{if(++seen%2048===0){await new Promise<void>(done=>setImmediate(done));signal?.throwIfAborted();}};
 const folders=[""];
 while(folders.length){
  const folder=folders.pop()!;
  for(const found of readdirSync(join(directory,folder),{withFileTypes:true})){
   const path=folder===""?found.name:folder+"/"+found.name;
   if(found.isDirectory())folders.push(path);else if(!Object.hasOwn(entries,path))remove(directory,path);
   await breathe();
  }
 }
 for(const [path,entry] of Object.entries(entries)){
  await breathe();
  const file=join(directory,path),info=lstatSync(file,{bigint:true,throwIfNoEntry:false});
  if(info!==undefined&&snapshotEntryMaterializedV1(directory,path,entry)&&(info.isSymbolicLink()||String(info.mtimeNs)===(written?.get(path)??entry[0].split(":",2)[1])||createHash("sha256").update(readFileSync(file)).digest("hex")===entry[1]))continue;
  delete entries[path];
  if(info!==undefined&&!info.isDirectory())remove(directory,path);
 }
}
