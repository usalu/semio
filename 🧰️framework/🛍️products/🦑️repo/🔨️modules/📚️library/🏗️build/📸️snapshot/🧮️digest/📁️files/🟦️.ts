import {createHash} from "node:crypto";
import {constants} from "node:fs";
import {open} from "node:fs/promises";
import {isAbsolute,join,relative} from "node:path";
import {snapshotLinkFingerprintV1} from "./🔗️link/🟦️.ts";
export {snapshotInsideTargetV1} from "./🔗️link/🟦️.ts";
import type {NativeSourceDigestReaderV1} from "../../../📥️source/🔬️observation/🟦️.ts";
import inventory from "../../📋️inventory/🔣️.json" with {type:"json"};
import transport from "../../../📥️source/🔬️observation/🔣️.json" with {type:"json"};
import {profileMarkV1} from "../../../⏱️profile/🟨️.mjs";

const worker=transport.definitions.Worker.const;

async function fileDigest(path:string,buffer:Buffer,signal:AbortSignal):Promise<string|null>{
 signal.throwIfAborted();
 const handle=await open(path,constants.O_RDONLY|constants.O_NONBLOCK).catch(error=>{
  if(error.code==="ENOENT"||error.code==="ENOTDIR")return undefined;
  throw error;
 });
 if(!handle)return null;
 try{
  if(!(await handle.stat()).isFile())return null;
  const hash=createHash("sha256");
  for(;;){
   signal.throwIfAborted();
   const {bytesRead}=await handle.read(buffer,0,buffer.length,null);
   if(bytesRead===0)break;
   hash.update(buffer.subarray(0,bytesRead));
  }
  return hash.digest("hex");
 }finally{await handle.close();}
}

type PhaseV1="snapshot:recorded-verdict"|"snapshot:copied-files";
async function withReader<T>(environment:NodeJS.ProcessEnv,operation:PhaseV1,run:(reader?:NativeSourceDigestReaderV1)=>Promise<T>){
 const executable=environment[inventory.definitions.Protocol.const.environment];
 if(environment[worker.environment]!=="1"||!executable||!isAbsolute(executable))return run();
 const {createNativeSourceDigestReaderV1}=await import("../../../📥️source/🔬️observation/🟦️.ts");
 const {receiveOrOpenScriptProcessInvocationV1,withIssuedResourceControlV1}=await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
 return receiveOrOpenScriptProcessInvocationV1(environment,"repository:build",original=>withIssuedResourceControlV1(original,operation,0,phase=>run(createNativeSourceDigestReaderV1(executable,original,phase))));
}

async function readFiles(root:string,paths:Iterable<string>,signal:AbortSignal,phase:PhaseV1,reader:NativeSourceDigestReaderV1|undefined,put:(path:string,hash:string|null)=>void){
 let buffer:Buffer|undefined,qualified=0;
 const batch:string[]=[];
 async function flush(){
  if(!batch.length)return;
  const digests=await reader?.(root,batch,signal);
  for(const [index,path] of batch.entries()){
   signal.throwIfAborted();
   const native=digests?.[index];
   if(native!=null)qualified++;
   put(path,native??await fileDigest(join(root,path),buffer??=Buffer.allocUnsafe(worker.chunkBytes),signal));
  }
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
 await withReader(environment,"snapshot:recorded-verdict",async reader=>{
  for(const [index,root] of [snapshot,live].entries())await readFiles(root,paths,signal,"snapshot:recorded-verdict",reader,(path,hash)=>result[index]!.set(path,hash));
 });
 return result;
}

/** 📁️ Hashes copied regular files in bounded batches and records links without dereferencing their targets. */
export async function snapshotFillHashesV1(directory:string,liveRoot:string,entries:Record<string,[string,string|null]>,paths:Iterable<string>,signal:AbortSignal=new AbortController().signal){
 signal.throwIfAborted();
 function* regular(){
  for(const path of paths){
   signal.throwIfAborted();
   const row=entries[path]!;
   if(row[1]!==null)continue;
   const target=row[0].split(":").slice(3).join(":");
   if(!target){yield path;continue;}
   row[1]=snapshotLinkFingerprintV1(liveRoot,target);
  }
 }
 await withReader(process.env,"snapshot:copied-files",reader=>readFiles(directory,regular(),signal,"snapshot:copied-files",reader,(path,hash)=>{
  if(hash===null)throw Error("Missing copied source / Kopierte Quelldatei fehlt: "+path);
  entries[path]![1]=hash;
 }));
}
