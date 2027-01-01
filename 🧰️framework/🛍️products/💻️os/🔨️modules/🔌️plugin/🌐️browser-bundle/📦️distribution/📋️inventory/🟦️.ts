import {withArtifactDescriptorSlotV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/📤️publication/📥️sources/🟦️.ts";
import {withArtifactDescriptorV1,artifactReadFlagsV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts";
import {createHash} from "node:crypto";
import {opendirSync,lstatSync,type Dir} from "node:fs";
import {lstat,open} from "node:fs/promises";
import {join,relative,resolve,isAbsolute,sep} from "node:path";
import { artifactsStorageSchema as publicationSchema } from "../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import { artifactsReadingSchema as readerSchema } from "../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
const policy=publicationSchema.definitions.Protocol.const,reading=readerSchema.definitions.Protocol.const;
/** 📋️ Enumerates a finite regular-file inventory one directory entry at a time. */
export function artifactFiles(root:string,maximumFiles:number=policy.maximumFiles,maximumBytes:number=policy.maximumOutputBytes):Map<string,string>{
 if(!isAbsolute(root)||resolve(root)!==root||root.length>policy.maximumPathUnits||!Number.isSafeInteger(maximumFiles)||maximumFiles<1||maximumFiles>policy.maximumFiles||!Number.isSafeInteger(maximumBytes)||maximumBytes<1||maximumBytes>policy.maximumOutputBytes)throw Error("Finite canonical browser inventory required");const base=lstatSync(root);if(!base.isDirectory()||base.isSymbolicLink())throw Error("Exact browser directory required");const files=new Map<string,string>(),stack:Dir[]=[];let count=0,bytes=0,failed=false;
 try{stack.push(opendirSync(root));while(stack.length){const directory=stack[stack.length-1]!,entry=directory.readSync();if(!entry){directory.closeSync();stack.pop();continue;}if(++count>reading.maximumEntries)throw Error("Browser inventory entry grant exceeded");const path=join(directory.path,entry.name);if(path.length>policy.maximumPathUnits)throw Error("Browser inventory path grant exceeded");const info=lstatSync(path);if(info.isSymbolicLink())throw Error("Symlink in browser artifact");if(info.isDirectory())stack.push(opendirSync(path));else if(info.isFile()&&info.nlink===1){if(files.size>=maximumFiles||!Number.isSafeInteger(info.size)||info.size>maximumBytes-bytes)throw Error("Browser inventory file or byte grant exceeded");bytes+=info.size;files.set(relative(root,path).split(sep).join("/"),path);}else throw Error("Browser artifact must contain unlinked regular files");}return files;}catch(error){failed=true;throw error;}finally{let closeFailed=false,primary:unknown;for(const directory of stack.reverse())try{directory.closeSync();}catch(error){if(!closeFailed){closeFailed=true;primary=error;}}if(!failed&&closeFailed)throw primary;}
}
async function inspectFileBody<T>(path:string,maximum:number,signal:AbortSignal|undefined,body:(file:Awaited<ReturnType<typeof open>>,size:number)=>Promise<T>):Promise<T>{
 signal?.throwIfAborted();if(!Number.isSafeInteger(maximum)||maximum<1||maximum>policy.maximumOutputBytes||path.length>policy.maximumPathUnits)throw Error("Finite artifact descriptor bound required");const before=await lstat(path,{bigint:true});const refusal=before.isSymbolicLink()?"is a symbolic link":!before.isFile()?"is not a regular file":before.nlink!==1n?`has ${before.nlink} hard links`:before.size>BigInt(maximum)?`has ${before.size} bytes, over the limit of ${maximum}`:undefined;if(refusal!==undefined)throw Error(`Finite unlinked artifact file required: ${path} ${refusal}`);const keys=["dev","ino","size","mode","mtimeNs","ctimeNs"]as const,same=(facts:typeof before)=>keys.every(key=>facts[key]===before[key]);
 return withArtifactDescriptorV1(()=>open(path,artifactReadFlagsV1()),async file=>{if(!same(await file.stat({bigint:true})))throw Error("Artifact descriptor changed");const result=await body(file,Number(before.size));signal?.throwIfAborted();if((await file.read(Buffer.alloc(1),0,1,Number(before.size))).bytesRead||!same(await file.stat({bigint:true}))||!same(await lstat(path,{bigint:true})))throw Error("Artifact extent changed");return result;});
}
function inspectFile<T>(path:string,maximum:number,signal:AbortSignal|undefined,body:(file:Awaited<ReturnType<typeof open>>,size:number)=>Promise<T>):Promise<T>{return withArtifactDescriptorSlotV1(()=>inspectFileBody(path,maximum,signal,body));}
/** 📄️ Copies only a pre-sized exact regular-file extent; copied bytes carry no reader authority. */
export function readArtifactBytesV1(path:string,maximum:number,signal?:AbortSignal):Promise<Uint8Array>{
 return inspectFile(path,maximum,signal,async(file,size)=>{const bytes=Buffer.alloc(size);let offset=0;while(offset<size){signal?.throwIfAborted();const row=await file.read(bytes,offset,Math.min(reading.chunkBytes,size-offset),offset);if(!row.bytesRead)throw Error("Artifact shrank");offset+=row.bytesRead;}return bytes;});
}
/** 🔎️ Reads only a finite prefix while retaining and rechecking its entire descriptor identity. */
export function readArtifactPrefixV1(path:string,length:number,maximum:number,signal?:AbortSignal):Promise<Uint8Array>{
 if(!Number.isSafeInteger(length)||length<1||length>reading.chunkBytes||length>maximum)throw Error("Finite artifact prefix required");return inspectFile(path,maximum,signal,async(file,size)=>{if(size<length)throw Error("Truncated artifact prefix");const bytes=Buffer.alloc(length);let offset=0;while(offset<length){signal?.throwIfAborted();const row=await file.read(bytes,offset,length-offset,offset);if(!row.bytesRead)throw Error("Artifact prefix shrank");offset+=row.bytesRead;}return bytes;});
}
/** 📏️ Visits a verified file extent in order with one borrowed, reusable chunk buffer. */
export function visitArtifactBytesV1(path: string, onLength: (size: number) => void, onBytes: (bytes: Uint8Array) => void, signal?: AbortSignal): Promise<void> {
 return inspectFile(path,policy.maximumOutputBytes,signal,async(file,size)=>{
  onLength(size);
  const buffer=Buffer.alloc(Math.min(reading.chunkBytes,size));
  let offset=0;
  while(offset<size){
   signal?.throwIfAborted();
   const row=await file.read(buffer,0,Math.min(buffer.length,size-offset),offset);
   if(!row.bytesRead)throw Error("Artifact shrank");
   onBytes(buffer.subarray(0,row.bytesRead));
   offset+=row.bytesRead;
  }
 });
}

/** 🧾️ Hashes an exact finite descriptor using one fixed buffer and checks its terminal extent. */
export async function fileDigest(path:string,signal?:AbortSignal):Promise<string>{
 const hash=createHash("sha256");
 await visitArtifactBytesV1(path,()=>{},bytes=>{hash.update(bytes);},signal);
 return hash.digest("hex");
}

/** 📡️ Consumes owned chunks from one finite, rechecked artifact descriptor. */
export function withArtifactByteStreamV1<T>(path:string,body:(chunks:AsyncIterable<Buffer>)=>Promise<T>,signal?:AbortSignal):Promise<T>{
 return inspectFile(path,policy.maximumOutputBytes,signal,async(file,size)=>{
  async function* chunks(){
   let offset=0;
   while(offset<size){
    signal?.throwIfAborted();
    const buffer=Buffer.alloc(Math.min(reading.chunkBytes,size-offset));
    const {bytesRead}=await file.read(buffer,0,buffer.length,offset);
    if(bytesRead===0)throw Error("Artifact shrank");
    offset+=bytesRead;
    yield buffer.subarray(0,bytesRead);
   }
  }
  return body(chunks());
 });
}
