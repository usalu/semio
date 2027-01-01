import {spawn} from "node:child_process";
import {lstatSync,readlinkSync} from "node:fs";
import {isAbsolute,join} from "node:path";
import {StringDecoder} from "node:string_decoder";
import {materializationBatchSizeV1,materializedBatchV1} from "./materialized.ts";
import transport from "./🔣️.json" with {type:"json"};
import {snapshotLinkFingerprintV1} from "../🧮️digest/📁️files/🔗️link/🟦️.ts";
import {profileMarkV1,profilePhaseV1} from "../../⏱️profile/🟨️.mjs";
import {snapshotExecutableV1,snapshotFingerprintExecutableV1,snapshotIdentityV1} from "./🪪️fingerprint/🟦️.ts";
import type {SnapshotProgressV1} from "../📈️progress/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

const protocol=transport.definitions.Protocol.const;
const unsigned=/^(?:0|[1-9][0-9]{0,19})$/u,mtime=/^(?:0|-?[1-9][0-9]{0,23})$/u;
const relative=(path:string)=>path.split("/").every(part=>part!==""&&part!=="."&&part!==".."&&!part.includes("\0"));
const invalid=()=>refuseBuildV1("invalid","snapshot.invalid-source-snapshot-inventory");

type RequestV1={root:string;roots:readonly string[];rustRoots:readonly string[];rootInputs:readonly string[];excludedSegments:readonly string[];heavyMembers:readonly string[]};

export type SnapshotAdjustmentsV1=ReadonlyMap<string,string|null>;
export const snapshotAdjustmentLimitV1=transport.definitions.DeltaRequest.properties.adjustments.maxItems;

type MaterializedEntryV1=readonly [fingerprint:string,digest:string|null];

/** 📏️ Checks the physical file extent or link identity of a copied source. */
export function snapshotEntryMaterializedV1(directory:string,path:string,[fingerprint,digest]:MaterializedEntryV1):boolean{
 const file=join(directory,path),info=lstatSync(file,{throwIfNoEntry:false});
 if(digest?.startsWith("link:"))return info?.isSymbolicLink()===true&&snapshotLinkFingerprintV1(directory,readlinkSync(file))===digest;
 return info?.isFile()===true&&String(info.size)===fingerprint.slice(0,fingerprint.indexOf(":"))&&snapshotExecutableV1(info.mode)===snapshotFingerprintExecutableV1(fingerprint);
}

/** 🧩️ Finds absent or incomplete files before an existing manifest can be reused. */
export async function snapshotUnmaterializedEntriesV1(directory:string,entries:Readonly<Record<string,MaterializedEntryV1>>|Iterable<readonly [string,string|null,string|null]>,signal?:AbortSignal,progress?:SnapshotProgressV1):Promise<string[]>{
 const incomplete:string[]=[];
 let count=0;
 const rows:Iterable<readonly [string,MaterializedEntryV1]>=Symbol.iterator in entries?function*(){for(const [path,print,hash] of entries as Iterable<readonly [string,string,string|null]>)yield [path,[print,hash]] as const;}():function*(){for(const path in entries)yield [path,(entries as Record<string,MaterializedEntryV1>)[path]!] as const;}();
 const observe=(path:string,entry:MaterializedEntryV1)=>snapshotEntryMaterializedV1(directory,path,entry);
 let native=isAbsolute(process.env[protocol.environment]??"");
 let nativeRows=0;
 const pending:(readonly [string,MaterializedEntryV1])[]=[];
 const flush=async()=>{
  signal?.throwIfAborted();
  const missing=native?await materializedBatchV1(directory,pending,observe,signal):undefined;
  if(missing!==undefined){nativeRows+=pending.length;incomplete.push(...missing);}
  else{
   native=false;
   for(const [path,entry] of pending){
    if(++count%4096===0){signal?.throwIfAborted();await new Promise<void>(done=>setTimeout(done,0));}
    if(!observe(path,entry))incomplete.push(path);
   }
  }
  signal?.throwIfAborted();
  progress?.(pending.length);
  pending.length=0;
 };
 for(const row of rows){pending.push(row);if(pending.length===materializationBatchSizeV1)await flush();}
 if(pending.length)await flush();
 signal?.throwIfAborted();
 if(nativeRows)profileMarkV1("snapshot.lane.materialization.native",String(nativeRows));
 return incomplete;
}

async function observe(request:RequestV1,executable:string,signal:AbortSignal|undefined,compare:((relative:string)=>string|undefined)|undefined,cut?:string,adjustments?:SnapshotAdjustmentsV1,progress?:SnapshotProgressV1,pathsOnly=false):Promise<{entries:Map<string,string>;paths:Set<string>|undefined;removed:string[]}|undefined>{
 signal?.throwIfAborted();
 const input=JSON.stringify({version:transport.definitions.Request.properties.version.const,...request,cut,...adjustments?.size?{adjustments:[...adjustments]}:{}});
 if(Buffer.byteLength(input)>protocol.maximumRequestBytes)return undefined;
 const deadline=new AbortController(),timeout=setTimeout(()=>deadline.abort(Error("source-snapshot-enumeration-timeout")),protocol.maximumMilliseconds);
 const active=signal?AbortSignal.any([signal,deadline.signal]):deadline.signal;
 let spawnError:Error|undefined;
 let command:Readonly<{stdout:AsyncIterable<Uint8Array>;closed:Promise<number|null>;kill:()=>void}>;
 try{
  if(typeof Bun!=="undefined"){
   const child=Bun.spawn([executable,cut?protocol.deltaArgument:protocol.argument],{cwd:request.root,stdin:Buffer.from(input),stdout:"pipe",stderr:"ignore",signal:active});
   command={stdout:child.stdout,closed:child.exited,kill:()=>{if(child.exitCode===null&&child.signalCode===null)child.kill();}};
  }else{
   const child=spawn(executable,[cut?protocol.deltaArgument:protocol.argument],{cwd:request.root,stdio:["pipe","pipe","ignore"],windowsHide:true,signal:active});
   child.on("error",error=>{spawnError=error;});child.stdin.on("error",error=>{spawnError??=error;});
   const closed=new Promise<number|null>(resolve=>child.once("close",resolve));child.stdin.end(input);
   command={stdout:child.stdout,closed,kill:()=>{if(child.exitCode===null&&child.signalCode===null)child.kill();}};
  }
 }catch(error){clearTimeout(timeout);if(active.aborted)throw active.reason;if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error;}
 const closed=command.closed;
 const decoder=new StringDecoder("utf8"),entries=new Map<string,string>(),paths=pathsOnly?new Set<string>():undefined,removed:string[]=[];
 let pending="",bytes=0,rows=0,bulkDirectories=0,ready=false,finished=false,mismatch=false,checked=0;
 function accept(line:string){
  if(!ready){if(line!==(cut?protocol.deltaReady:protocol.ready))throw invalid();ready=true;return;}
  if(finished)throw invalid();
  const row:unknown=JSON.parse(line);
  if(!Array.isArray(row)){
   if(!row||typeof row!=="object"||Object.keys(row).length!==3||!("version" in row)||row.version!==1||!("rows" in row)||row.rows!==rows
     ||!("bulkDirectories" in row)||typeof row.bulkDirectories!=="number"||!Number.isSafeInteger(row.bulkDirectories)||row.bulkDirectories<0)throw invalid();
   bulkDirectories=row.bulkDirectories;finished=true;return;
  }
  if(++rows>protocol.maximumRows)throw invalid();
  if(cut&&row.length===2&&typeof row[0]==="string"&&relative(row[0])&&row[1]===null){removed.push(row[0]);return;}
  if(row.length!==6)throw invalid();
  const [path,size,modified,inode,executable,link]=row;
  if(typeof path!=="string"||!relative(path)||typeof size!=="string"||!unsigned.test(size)||typeof modified!=="string"||!mtime.test(modified)
    ||typeof inode!=="string"||!unsigned.test(inode)||typeof executable!=="boolean"||(link!==null&&typeof link!=="string"))throw invalid();
  const checking=compare&&(checked<16||link!==null);
  const identity=checking||!paths?snapshotIdentityV1(size,modified,inode,executable,link):undefined;
  if(compare&&checking){checked++;if(compare(path)!==identity)mismatch=true;}
  if(paths)paths.add(path);else entries.set(path,identity!);
 }
 try{
  for await(const chunk of command.stdout){
   active.throwIfAborted();
   bytes+=chunk.length;
   if(bytes>protocol.maximumStreamBytes+protocol.maximumRecordBytes)throw invalid();
   pending+=decoder.write(chunk);
   let from=0;const observedBefore=rows;
   for(let end=pending.indexOf("\n");end>=0;end=pending.indexOf("\n",from)){
    if(end-from>protocol.maximumRecordBytes)throw invalid();
    accept(pending.slice(from,end));from=end+1;
   }
   pending=pending.slice(from);
   if(pending.length>protocol.maximumRecordBytes)throw invalid();
   if(!mismatch&&rows>observedBefore)progress?.(rows-observedBefore);
  }
  const code=await closed;
  active.throwIfAborted();
  if(code===65)throw invalid();
  if(code===75||mismatch||!ready&&(!spawnError||["ENOENT","EPIPE"].includes((spawnError as NodeJS.ErrnoException).code??"")))return undefined;
  if(spawnError)throw spawnError;
  if(code!==0||!finished||pending+decoder.end()!=="")throw invalid();
  profileMarkV1(cut?"snapshot.native-delta.complete":"snapshot.native-enumeration.complete",JSON.stringify({rows,bulkDirectories,...adjustments?.size?{adjusted:adjustments.size}:{}}));
  return {entries,paths,removed};
 }catch(error){
  if(active.aborted)throw active.reason;
  const code=(error as NodeJS.ErrnoException).code;
  if(!ready&&code==="ENOENT")return undefined;
  throw error;
 }finally{
  clearTimeout(timeout);
  command.kill();
  await closed;
 }
}

/** 🪪️ Observes exactly the stat fingerprints used by the snapshot capture's consistency check. */
export function snapshotNativeFingerprintsV1(request:RequestV1,signal?:AbortSignal,compare?:(relative:string)=>string|undefined,executable=process.env[protocol.environment],progress?:SnapshotProgressV1):Promise<Map<string,string>|undefined>{
 if(!executable||!isAbsolute(executable))return Promise.resolve(undefined);
 return profilePhaseV1("snapshot.native-enumeration",async()=>(await observe(request,executable,signal,compare,undefined,undefined,progress))?.entries);
}


/** 🧺️ Collects the first occurrence of each validated path without retaining fingerprints. */
export async function snapshotNativePathsV1(request:RequestV1,signal?:AbortSignal,compare?:(relative:string)=>string|undefined,executable=process.env[protocol.environment],progress?:SnapshotProgressV1):Promise<string[]|undefined>{
 if(!executable||!isAbsolute(executable))return undefined;
 const result=await profilePhaseV1("snapshot.native-enumeration",()=>observe(request,executable,signal,compare,undefined,undefined,progress,true));
 return result&&[...result.paths!];
}

/** 🌓️ Compares a current physical closure with its leased, closed manifest. */
export async function snapshotNativeDeltaV1(request:RequestV1,cut:string,signal?:AbortSignal,compare?:(relative:string)=>string|undefined,executable=process.env[protocol.environment],adjustments?:SnapshotAdjustmentsV1,progress?:SnapshotProgressV1):Promise<{todo:string[];gone:string[]}|undefined>{
 if(!executable||!isAbsolute(executable))return undefined;
 const result=await profilePhaseV1("snapshot.native-delta",()=>observe(request,executable,signal,compare,cut,adjustments,progress));
 return result&&{todo:[...result.entries.keys()],gone:result.removed};
}
