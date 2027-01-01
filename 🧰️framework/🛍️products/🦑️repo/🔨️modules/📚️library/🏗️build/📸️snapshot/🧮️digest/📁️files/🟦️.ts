import {createHash} from "node:crypto";
import {constants} from "node:fs";
import {open} from "node:fs/promises";
import {isAbsolute,join,relative} from "node:path";
import {snapshotLinkFingerprintV1} from "./🔗️link/🟦️.ts";
export {snapshotInsideTargetV1} from "./🔗️link/🟦️.ts";
import type {NativeSourceFileReaderV1} from "../../../📥️source/🔬️observation/🟦️.ts";
import {snapshotExecutableV1,snapshotFingerprintExecutableV1,snapshotFingerprintLinkV1} from "../../📋️inventory/🪪️fingerprint/🟦️.ts";
import {snapshotDigestValueV1} from "../🟦️.ts";
import inventory from "../../📋️inventory/🔣️.json" with {type:"json"};
import transport from "../../../📥️source/🔬️observation/🔣️.json" with {type:"json"};
import {profileMarkV1} from "../../../⏱️profile/🟨️.mjs";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

const worker=transport.definitions.Worker.const;
type FileObservation=Readonly<{sha256:string;executable:boolean}>;

async function observeFile(path:string,buffer:Buffer,signal:AbortSignal):Promise<FileObservation|null>{
 signal.throwIfAborted();
 const handle=await open(path,constants.O_RDONLY|constants.O_NONBLOCK).catch(error=>{
  if(error.code==="ENOENT"||error.code==="ENOTDIR")return undefined;
  throw error;
 });
 if(!handle)return null;
 try{
  const before=await handle.stat({bigint:true});
  if(!before.isFile())return null;
  const hash=createHash("sha256");
  for(let remaining=before.size;remaining>0n;){
   signal.throwIfAborted();
   const {bytesRead}=await handle.read(buffer,0,Math.min(buffer.length,Number(remaining)),null);
   if(bytesRead===0)throw refuseBuildV1("failed","snapshot.source-changed-during-observation",{path:String(path)});
   hash.update(buffer.subarray(0,bytesRead));
   remaining-=BigInt(bytesRead);
  }
  const after=await handle.stat({bigint:true}),executable=snapshotExecutableV1(before.mode);
  if(before.mtimeNs!==after.mtimeNs||before.ctimeNs!==after.ctimeNs||before.size!==after.size||executable!==snapshotExecutableV1(after.mode))throw refuseBuildV1("failed","snapshot.source-changed-during-observation",{path:String(path)});
  signal.throwIfAborted();
  return {sha256:hash.digest("hex"),executable};
 }finally{await handle.close();}
}

type PhaseV1="snapshot:recorded-verdict"|"snapshot:copied-files";
/** 🧭️ Borrows the existing snapshot source observer under the owning command's issued phase. */
export async function withSnapshotSourceFileReaderV1<T>(environment:NodeJS.ProcessEnv,operation:PhaseV1|"snapshot:held-cargo-source",run:(reader?:NativeSourceFileReaderV1)=>Promise<T>){
 const executable=environment[inventory.definitions.Protocol.const.environment];
 if(environment[worker.environment]!=="1"||!executable||!isAbsolute(executable))return run();
 const {createNativeSourceFileReaderV1}=await import("../../../📥️source/🔬️observation/🟦️.ts");
 const {receiveOrOpenScriptProcessInvocationV1,withIssuedResourceControlV1}=await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
 return receiveOrOpenScriptProcessInvocationV1(environment,"repository:build",original=>withIssuedResourceControlV1(original,operation,0,phase=>run(createNativeSourceFileReaderV1(executable,original,phase))));
}

async function readFiles(root:string,paths:Iterable<string>,signal:AbortSignal,phase:PhaseV1,reader:NativeSourceFileReaderV1|undefined,put:(path:string,file:FileObservation|null)=>void,progress?:(settled:number)=>void){
 let buffer:Buffer|undefined,qualified=0;
 const batch:string[]=[];
 async function flush(){
  if(!batch.length)return;
  const files=await reader?.(root,batch,signal);
  for(const [index,path] of batch.entries()){
   signal.throwIfAborted();
   const native=files?.[index];
   if(native!=null)qualified++;
   put(path,native??await observeFile(join(root,path),buffer??=Buffer.allocUnsafe(worker.chunkBytes),signal));
  }
  signal.throwIfAborted();progress?.(batch.length);
  batch.length=0;
 }
 for(const path of paths){
  signal.throwIfAborted();batch.push(path);
  if(batch.length===worker.maximumFiles)await flush();
 }
 await flush();
 if(reader)profileMarkV1(phase==="snapshot:copied-files"?"snapshot.capture.native-digests":"snapshot.verdict.native-digests",String(qualified));
}

/** 🔬️ Observes exactly the recorded sources in both trees, preserving link targets and missing paths. */
export async function recordedSnapshotHashesV1(snapshot:string,live:string,paths:readonly string[],signal:AbortSignal,environment:NodeJS.ProcessEnv){
 const result=[new Map<string,string|null>(),new Map<string,string|null>()] as const;
 if(!paths.length)return result;
 await withSnapshotSourceFileReaderV1(environment,"snapshot:recorded-verdict",async reader=>{
  for(const [index,root] of [snapshot,live].entries())await readFiles(root,paths,signal,"snapshot:recorded-verdict",reader,(path,file)=>result[index]!.set(path,file?snapshotDigestValueV1(file.sha256,file.executable):null));
 });
 return result;
}

/** 🔌️ Reads owned capture rows and records a completed hash. */
export type SnapshotHashEntriesV1=Readonly<{get:(path:string)=>readonly [fingerprint:string,hash:string|null]|undefined;setHash:(path:string,hash:string)=>void}>;

/** 🗂️ Adapts the owned in-memory capture entries without copying them. */
export function snapshotHashEntriesPortV1(entries:Record<string,[string,string|null]>):SnapshotHashEntriesV1{
 return {get:path=>entries[path],setHash:(path,hash)=>{entries[path]![1]=hash;}};
}

/** 📁️ Hashes copied regular files in bounded batches and records links without dereferencing their targets. */
export async function snapshotFillHashesV1(directory:string,liveRoot:string,entries:SnapshotHashEntriesV1,paths:Iterable<string>,signal:AbortSignal=new AbortController().signal,progress?:(settled:number)=>void,environment:NodeJS.ProcessEnv=process.env){
 signal.throwIfAborted();
 function* regular(){
  for(const path of paths){
   signal.throwIfAborted();
   const row=entries.get(path)!;
   if(row[1]!==null)continue;
   const target=snapshotFingerprintLinkV1(row[0]);
   if(!target){yield path;continue;}
   entries.setHash(path,snapshotLinkFingerprintV1(liveRoot,target));
   progress?.(1);
  }
 }
 await withSnapshotSourceFileReaderV1(environment,"snapshot:copied-files",reader=>readFiles(directory,regular(),signal,"snapshot:copied-files",reader,(path,file)=>{
  if(file===null)throw refuseBuildV1("failed","snapshot.missing-copied-source",{path:String(path)});
  const row=entries.get(path)!;
  if(file.executable!==snapshotFingerprintExecutableV1(row[0]))throw refuseBuildV1("invalid","snapshot.copied-source-execute-permission-differs",{path:String(path)});
  entries.setHash(path,file.sha256);
 },progress));
}
