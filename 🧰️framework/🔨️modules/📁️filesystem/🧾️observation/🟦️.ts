import {constants} from "node:fs";
import {lstat,open,stat} from "node:fs/promises";
import {createHash} from "node:crypto";
import {isAbsolute} from "node:path";
import {withArtifactDescriptorV1} from "./📁️descriptor/🟦️.ts";

/** 🧾️ One regular physical file observation, independent of any catalog or application. */
export type PhysicalFileClaimV1=Readonly<{path:string;sha256:string;byteLength:number}>;
/** 📥️ The admitted bytes transferred to the caller with their same-descriptor claim. */
export type PhysicalFileReadV1=Readonly<{claim:PhysicalFileClaimV1;bytes:Uint8Array}>;
/** 📊️ Filesystem operations and exact bytes observed under the supplied authority. */
export type FileObservationProgressV1=Readonly<{phase:"admit"|"opened"|"read"|"complete"|"recheck";bytes:number;totalBytes:number;work:number;totalWork?:number}>;
/** 🎛️ Required finite byte, operation, chunk, cancellation, deadline and progress authority. */
export type FileObservationControlV1=Readonly<{maxBytes:number;maxWork:number;chunkBytes:number;cancelled():boolean;remainingMs():number;onProgress(progress:FileObservationProgressV1):void}>;
/** 🛑️ First-party refusal categories with no backend type in the public interface. */
export type FileObservationRefusalV1="invalid-control"|"not-regular"|"byte-capacity"|"work-capacity"|"cancelled"|"deadline"|"changed"|"io";
/** ⏱️ Identifies the operation boundary at which observation noticed an expired deadline. */
export type FileObservationDeadlineCheckpointV1 =
  | "before-path-stat" | "after-path-stat" | "after-admit-progress"
  | "before-open" | "after-open" | "before-opened-stat" | "after-opened-stat" | "after-opened-progress"
  | "before-read" | "after-read" | "after-read-progress"
  | "before-final-stat" | "after-final-stat" | "before-final-path-stat" | "after-final-path-stat"
  | "after-close" | "after-complete-progress";
/** ⚠️ Retains the owned refusal identity across filesystem backends. */
export class FileObservationErrorV1 extends Error {
  readonly code: FileObservationRefusalV1;
  readonly path: string;
  readonly checkpoint?: FileObservationDeadlineCheckpointV1;

  constructor(code: FileObservationRefusalV1, path: string, checkpoint?: FileObservationDeadlineCheckpointV1) {
    super("Physical file observation: " + code + ": " + path + (checkpoint ? " [" + checkpoint + "]" : ""));
    this.name = "FileObservationErrorV1";
    this.code = code;
    this.path = path;
    if (checkpoint) this.checkpoint = checkpoint;
  }
}
const integer=(value:number,minimum:number)=>Number.isSafeInteger(value)&&value>=minimum;

async function physicalFileObservationV1(path:string,control:FileObservationControlV1,retain:boolean,onChunk?:(bytes:Uint8Array)=>void):Promise<{claim:PhysicalFileClaimV1;bytes:Uint8Array|null}>{
 const refuse=(code:FileObservationRefusalV1):never=>{throw new FileObservationErrorV1(code,path);};
 if(typeof path!=="string"||!isAbsolute(path)||!control)refuse("invalid-control");
 const {maxBytes,maxWork,chunkBytes,cancelled,remainingMs,onProgress}=control;
 if(!integer(maxBytes,0)||!integer(maxWork,1)||!integer(chunkBytes,1)||chunkBytes>1048576||typeof cancelled!=="function"||typeof remainingMs!=="function"||typeof onProgress!=="function")refuse("invalid-control");
 let work=0,length=0,total=0,chunk:Buffer|undefined,retained:Uint8Array|undefined;
 const check = (checkpoint: FileObservationDeadlineCheckpointV1) => {
  if (cancelled.call(control)) refuse("cancelled");
  const remaining = remainingMs.call(control);
  if (!Number.isFinite(remaining)) refuse("invalid-control");
  if (remaining <= 0) throw new FileObservationErrorV1("deadline", path, checkpoint);
 };
 const admit = (checkpoint: FileObservationDeadlineCheckpointV1) => {
  check(checkpoint);
  if (work >= maxWork) refuse("work-capacity");
  work++;
 };
 const progress = (phase: Exclude<FileObservationProgressV1["phase"], "recheck">) => {
  onProgress.call(control, Object.freeze({phase, bytes: length, totalBytes: total, work}));
  check(`after-${phase}-progress`);
 };
 let present=false;
 const filesystem=async<T>(body:()=>Promise<T>):Promise<T>=>{try{return await body();}catch(error){return refuse(present&&["ENOENT","ENOTDIR"].includes((error as {code?:string}|null)?.code??"")?"changed":"io");}};
 try{
  admit("before-path-stat");
  const before = await filesystem(() => lstat(path));
  present = true;
  check("after-path-stat");
  if(!before.isFile()||before.isSymbolicLink()||!integer(before.size,0))refuse("not-regular");total=before.size;if(total>maxBytes)refuse("byte-capacity");if(Math.ceil(total/chunkBytes)+5>maxWork)refuse("work-capacity");progress("admit");
  const same=(stat:typeof before)=>stat.isFile()&&!stat.isSymbolicLink()&&stat.dev===before.dev&&stat.ino===before.ino&&stat.size===before.size&&stat.mtimeMs===before.mtimeMs&&stat.ctimeMs===before.ctimeMs;
  admit("before-open");
  const claim=await withArtifactDescriptorV1(async()=>{const file=await filesystem(()=>open(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0)));return{file,close:()=>filesystem(()=>file.close())};},async({file})=>{
   check("after-open");
   admit("before-opened-stat");
   const opened = await filesystem(() => file.stat());
   check("after-opened-stat");
   if (!same(opened)) refuse("changed");
   progress("opened");
   const hash=createHash("sha256"),buffer=chunk=Buffer.alloc(Math.min(chunkBytes,Math.max(1,total)));if(retain)retained=new Uint8Array(total);
   while (length < total) {
    admit("before-read");
    const read = await filesystem(() => file.read(buffer, 0, Math.min(buffer.length, total - length), length));
    check("after-read");
    if (read.bytesRead === 0) refuse("changed");
    const bytes = buffer.subarray(0, read.bytesRead);
    retained?.set(bytes, length);
    length += read.bytesRead;
    hash.update(bytes);
    onChunk?.(bytes);
    progress("read");
   }
   admit("before-final-stat");
   const after = await filesystem(() => file.stat());
   check("after-final-stat");
   admit("before-final-path-stat");
   const linked = await filesystem(() => lstat(path));
   check("after-final-path-stat");
   if (length !== total || !same(after) || !same(linked)) refuse("changed");
   return Object.freeze({path, sha256: hash.digest("hex"), byteLength: length});
  });
  check("after-close");
  progress("complete");
  const bytes = retained ?? null;
  retained = undefined;
  return {claim, bytes};
 }finally{chunk?.fill(0);retained?.fill(0);}
}

/** 🔍️ Hashes bounded asynchronous chunks while joining descriptor and path identity before and after reading. A visitor can inspect each borrowed chunk during the callback.
 * @see ./🧬️schema/🔣️.json
 */
export async function observePhysicalFileV1(path:string,control:FileObservationControlV1,onChunk?:(bytes:Uint8Array)=>void):Promise<PhysicalFileClaimV1>{return(await physicalFileObservationV1(path,control,false,onChunk)).claim;}

/** 📖️ Reads only after exact byte/work admission and transfers one private, custody-checked output.
 * @see ./🧫️fixtures/🔣️.json
 */
export async function readPhysicalFileV1(path:string,control:FileObservationControlV1):Promise<PhysicalFileReadV1>{const observed=await physicalFileObservationV1(path,control,true);if(observed.bytes===null)throw new FileObservationErrorV1("io",path);return Object.freeze({claim:observed.claim,bytes:observed.bytes});}


/** 📋️ Reads a small status record off the event loop, with a byte bound and optional freshness and physical-file requirements. */
export async function readBoundedRecordV1(path:string,maximum:number,options:Readonly<{signal?:AbortSignal;freshAfter?:number;physical?:boolean}>={}):Promise<Readonly<{text:string;modifiedMs:number}>|undefined>{
 if(options.signal?.aborted||!integer(maximum,0))return undefined;
 try{
  const before=await (options.physical?lstat:stat)(path);
  if(options.signal?.aborted||!before.isFile()||before.size>maximum||before.mtimeMs<(options.freshAfter??-Infinity))return undefined;
  const file=await open(path,constants.O_RDONLY|(constants.O_NONBLOCK??0)|(options.physical?(constants.O_NOFOLLOW??0):0));
  try{
   if(options.signal?.aborted)return undefined;
   const opened=await file.stat();
   if(!opened.isFile()||opened.dev!==before.dev||opened.ino!==before.ino||opened.size!==before.size||opened.mtimeMs!==before.mtimeMs)return undefined;
   const bytes=Buffer.alloc(opened.size+1);
   let used=0;
   while(used<bytes.length){
    if(options.signal?.aborted)return undefined;
    const {bytesRead}=await file.read(bytes,used,bytes.length-used,used);
    if(bytesRead===0)break;
    used+=bytesRead;
   }
   if(!options.signal?.aborted&&used===opened.size)return {text:bytes.toString("utf8",0,used),modifiedMs:opened.mtimeMs};
  }finally{await file.close();}
 }catch{}
}
