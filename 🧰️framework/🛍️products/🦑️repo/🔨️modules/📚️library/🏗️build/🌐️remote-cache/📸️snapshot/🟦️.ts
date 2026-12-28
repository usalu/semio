import {mkdir,open,readdir,rename,rm,stat} from "node:fs/promises";
import {createReadStream} from "node:fs";
import {dirname,join} from "node:path";
import {createInterface} from "node:readline";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import type {RemoteCacheMetaV1} from "../🏷️retention/🟦️.ts";

const policy=schema.definitions.Policy.const,texts=schema.definitions.Texts.const;

/** 📸️ The numbers of the index snapshot, as authored in `./🧬️schema/🔣️.json`. */
export const REMOTE_CACHE_SNAPSHOT_POLICY_V1=Object.freeze({...policy});

/** 🔄️ Whether a pass of the store reads every file again instead of listing the names and reading what is new: only without rows to trust (no scan and no snapshot), or once `fullScanMilliseconds` passed since the last full scan. A store is the only writer of its directory, and reading a few hundred thousand files costs tens of minutes of a busy disk, so the interval is a day. */
export const remoteCacheScanIsFullV1=(indexed:boolean,sinceFullMilliseconds:number,fullScanMilliseconds:number=policy.fullScanMilliseconds):boolean=>!indexed||sinceFullMilliseconds>=fullScanMilliseconds;

/** 🧾️ One entry of the snapshot: its key, size and last use, and the sidecar document the index holds for it. */
export type RemoteCacheSnapshotRowV1=Readonly<{key:string;size:number;accessed:number;meta?:RemoteCacheMetaV1|undefined}>;

/** 🔌️ Cancellation and the turn a long write or read gives the event loop. */
export type RemoteCacheSnapshotHooksV1=Readonly<{signal?:AbortSignal;turn?:()=>Promise<void>}>;

/** 💬️ The text of one message of the snapshot in a language (`en` or `de`, no default). */
export const remoteCacheSnapshotTextV1=(language:"en"|"de",name:keyof typeof texts.en,values:Readonly<Record<string,string|number>>={}):string=>texts[language][name].replace(/\{(\w+)\}/gu,(_,key:string)=>String(values[key]??""));

/** 🧬️ The text of one line of the snapshot: the header, an entry or the end line. */
export const encodeRemoteCacheSnapshotHeaderV1=(savedAt:number):string=>JSON.stringify({version:policy.version,savedAt});
export const encodeRemoteCacheSnapshotRowV1=(row:RemoteCacheSnapshotRowV1):string=>JSON.stringify(row.meta===undefined?[row.key,row.size,row.accessed]:[row.key,row.size,row.accessed,row.meta]);
export const encodeRemoteCacheSnapshotEndV1=(entries:number):string=>JSON.stringify({end:entries});

/** 🔬️ Reads the lines of a snapshot in order: `visit` gets each entry; answers the time it was saved and the number of entries, or the reason it is rejected (`truncated`, `version`, `damaged`). */
export async function readRemoteCacheSnapshotLinesV1(lines:AsyncIterable<string>|Iterable<string>,visit:(row:RemoteCacheSnapshotRowV1)=>void,hooks:RemoteCacheSnapshotHooksV1={}):Promise<Readonly<{ok:true;savedAt:number;entries:number}>|Readonly<{ok:false;reason:"truncated"|"version"|"damaged"}>>{
 let savedAt:number|undefined,entries=0,ended:number|undefined;
 try{
  for await(const line of lines){
   if(line==="")continue;
   if(ended!==undefined)return {ok:false,reason:"damaged"};
   const value:unknown=JSON.parse(line);
   if(savedAt===undefined){
    const head=value as {version?:unknown;savedAt?:unknown};
    if(head===null||typeof head!=="object"||head.version!==policy.version)return {ok:false,reason:"version"};
    if(typeof head.savedAt!=="number"||!Number.isFinite(head.savedAt))return {ok:false,reason:"damaged"};
    savedAt=head.savedAt;continue;
   }
   if(Array.isArray(value)){
    const [key,size,accessed,meta]=value as [unknown,unknown,unknown,unknown];
    if(typeof key!=="string"||typeof size!=="number"||typeof accessed!=="number"||!(size>=0)||!Number.isFinite(accessed)||(meta!==undefined&&(meta===null||typeof meta!=="object")))return {ok:false,reason:"damaged"};
    visit({key,size,accessed,...meta===undefined?{}:{meta:meta as RemoteCacheMetaV1}});entries++;
    if(entries%policy.batchRows===0){hooks.signal?.throwIfAborted();await hooks.turn?.();}
    continue;
   }
   const tail=value as {end?:unknown};
   if(tail===null||typeof tail!=="object"||typeof tail.end!=="number")return {ok:false,reason:"damaged"};
   ended=tail.end;
  }
 }catch(error){if(hooks.signal?.aborted===true)throw error;return {ok:false,reason:"damaged"};}
 if(savedAt===undefined||ended!==entries)return {ok:false,reason:"truncated"};
 return {ok:true,savedAt,entries};
}

/** 📖️ Reads the snapshot file with bounded memory (one line at a time); a missing file is `truncated`. */
export async function readRemoteCacheSnapshotV1(path:string,visit:(row:RemoteCacheSnapshotRowV1)=>void,hooks:RemoteCacheSnapshotHooksV1={}){
 const stream=createReadStream(path,{encoding:"utf8"});
 const failed=new Promise<never>((_,reject)=>stream.once("error",reject));failed.catch(()=>undefined);
 try{return await Promise.race([readRemoteCacheSnapshotLinesV1(createInterface({input:stream,crlfDelay:Infinity}),visit,hooks),failed]);}
 catch(error){if(hooks.signal?.aborted===true)throw error;return {ok:false,reason:"truncated"} as const;}
 finally{stream.destroy();}
}

/** 🧹️ Removes the temporary files a writer of this folder left behind: a process that ended between its write and its rename (a killed server leaves the whole snapshot, hundreds of megabytes) never removes it. A file goes when the process its name carries is gone, or when nobody wrote to it for `leftoverMilliseconds`; answers the bytes freed. */
export async function sweepRemoteCacheLeftoversV1(directory:string,alive:(pid:number)=>boolean,now:number=Date.now()):Promise<number>{
 let freed=0;
 for(const name of await readdir(directory).catch(()=>[] as string[])){
  const owner=/\.(\d+)(?:\.[a-z]+)?\.tmp$/u.exec(name);if(owner===null)continue;
  const path=join(directory,name),info=await stat(path).catch(()=>undefined);if(info===undefined||alive(Number(owner[1]))&&now-info.mtimeMs<policy.leftoverMilliseconds)continue;
  await rm(path,{force:true});freed+=info.size;
 }
 return freed;
}

/** 💾️ Writes the snapshot of `rows` to `path` (a temporary name in the same directory, then a rename) with bounded memory: a batch of lines at a time; answers the number of entries. A cancelled write leaves the previous snapshot. */
export async function writeRemoteCacheSnapshotV1(path:string,savedAt:number,rows:Iterable<RemoteCacheSnapshotRowV1>,hooks:RemoteCacheSnapshotHooksV1={}):Promise<number>{
 await mkdir(dirname(path),{recursive:true});
 const temporary=`${path}.${process.pid}.tmp`,handle=await open(temporary,"w");
 let entries=0,batch:string[]=[encodeRemoteCacheSnapshotHeaderV1(savedAt)];
 try{
  for(const row of rows){
   batch.push(encodeRemoteCacheSnapshotRowV1(row));entries++;
   if(batch.length>=policy.batchRows){await handle.write(batch.join("\n")+"\n");batch=[];hooks.signal?.throwIfAborted();await hooks.turn?.();}
  }
  batch.push(encodeRemoteCacheSnapshotEndV1(entries));await handle.write(batch.join("\n")+"\n");await handle.close();
  hooks.signal?.throwIfAborted();await rename(temporary,path);return entries;
 }catch(error){await handle.close().catch(()=>undefined);await rm(temporary,{force:true});throw error;}
}
