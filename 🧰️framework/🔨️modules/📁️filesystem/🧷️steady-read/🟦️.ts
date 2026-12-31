import {constants,lstatSync,realpathSync,type BigIntStats} from "node:fs";
import {open} from "node:fs/promises";
import {join} from "node:path";

/** 🔌️ One open file: its facts, one chunk at a position and the closing. */
export type SteadyReadHandleV1=Readonly<{stat():Promise<BigIntStats>;read(buffer:Uint8Array,position:number):Promise<number>;close():Promise<void>}>;
/** 🔌️ All a steady read touches: a look that follows no link, the real place of a path and a read-only handle; nothing lists, writes or removes. */
export type SteadyReadPortsV1=Readonly<{lstat(path:string):BigIntStats|undefined;realpath(path:string):string;open(path:string):Promise<SteadyReadHandleV1>}>;
/** 🔎️ How a named file stands below a folder: `outside` is a part that is no plain name, `linked` a link at a part, `escapes` a real place that is not the named one, `not-a-folder` names the part (by its index) where a folder was expected. */
export type SteadyLookV1=Readonly<{state:"outside"}|{state:"linked"}|{state:"escapes"}|{state:"missing"}|{state:"not-a-file"}|{state:"not-a-folder";at:number}|{state:"there";path:string;stats:BigIntStats}>;

/** 💽️ The real disk: nanosecond times, and a handle that follows no link at the file and waits for nothing. */
export const steadyReadPortsV1:SteadyReadPortsV1=Object.freeze({
 lstat:(path:string)=>{try{return lstatSync(path,{bigint:true});}catch(error){if(["ENOENT","ENOTDIR"].includes(String((error as NodeJS.ErrnoException).code)))return undefined;throw error;}},
 realpath:(path:string)=>realpathSync(path),
 open:async(path:string)=>{
  const file=await open(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0));
  return{stat:()=>file.stat({bigint:true}),read:async(buffer:Uint8Array,position:number)=>(await file.read(buffer,0,buffer.length,position)).bytesRead,close:()=>file.close()};
 },
});

const same=(first:BigIntStats,second:BigIntStats):boolean=>(["dev","ino","size","mtimeNs","ctimeNs"] as const).every(fact=>first[fact]===second[fact]);

/** 🔎️ Whether the file named by `parts` below `base` is there as a real file below real folders: no link at any part (`base` itself may be reached through one) and its real place is the named one. Pure apart from the looks of its ports. */
export function steadyLookV1(ports:SteadyReadPortsV1,base:string,parts:readonly string[]):SteadyLookV1{
 if(parts.length===0||parts.some(part=>part===""||part==="."||part===".."||/[/\\\0]/u.test(part)))return{state:"outside"};
 let path=base;
 for(const [at,part] of parts.entries()){
  path=join(path,part);
  const stats=ports.lstat(path);
  if(stats===undefined)return{state:"missing"};
  if(stats.isSymbolicLink())return{state:"linked"};
  if(at<parts.length-1){if(!stats.isDirectory())return{state:"not-a-folder",at};continue;}
  if(!stats.isFile())return{state:"not-a-file"};
  return ports.realpath(path).normalize("NFC")===join(ports.realpath(base),...parts).normalize("NFC")?{state:"there",path,stats}:{state:"escapes"};
 }
 return{state:"missing"};
}

/** 🏁️ How a steady read ended: the bytes of the whole file, why it was not read, or `changed`. */
export type SteadyEndV1=Exclude<SteadyLookV1,{state:"there"}>|Readonly<{state:"changed"}|{state:"read";bytes:number}>;
/** 🧩️ One chunk with the bytes read so far and the size of the file. */
export type SteadyChunkV1=Readonly<{chunk:Uint8Array;done:number;total:number}>;

/** 🧷️ Reads one file in chunks and only the one that was looked at: it is opened, the handle is compared with the looked-at path, each chunk is a buffer of its own, and the signal ends it between two chunks. If device, inode, size or times differ before or after, or the path no longer leads to that file, it returns `changed` and what was yielded must be thrown away. The handle is closed however the reading ends. */
export async function* steadyChunksV1(ports:SteadyReadPortsV1,base:string,parts:readonly string[],input:Readonly<{signal:AbortSignal;chunkBytes:number}>):AsyncGenerator<SteadyChunkV1,SteadyEndV1,void>{
 input.signal.throwIfAborted();
 const found=steadyLookV1(ports,base,parts);
 if(found.state!=="there")return found;
 const handle=await ports.open(found.path).catch((error:NodeJS.ErrnoException)=>{if(error.code==="ENOENT"||error.code==="ELOOP")return undefined;throw error;});
 if(handle===undefined)return{state:"changed"};
 try{
  const held=await handle.stat();
  if(!held.isFile()||!same(found.stats,held))return{state:"changed"};
  const size=Number(held.size);
  let done=0;
  while(done<size){
   input.signal.throwIfAborted();
   const buffer=Buffer.allocUnsafe(Math.min(input.chunkBytes,size-done)),got=await handle.read(buffer,done);
   if(got===0)break;
   done+=got;
   yield{chunk:buffer.subarray(0,got),done,total:size};
  }
  input.signal.throwIfAborted();
  const after=await handle.stat(),looked=steadyLookV1(ports,base,parts);
  return done===size&&same(held,after)&&looked.state==="there"&&same(held,looked.stats)?{state:"read",bytes:size}:{state:"changed"};
 }finally{await handle.close();}
}

/** 🧷️ `steadyChunksV1` for a consumer that takes each chunk as it comes. */
export async function steadyReadV1(ports:SteadyReadPortsV1,base:string,parts:readonly string[],input:Readonly<{signal:AbortSignal;chunkBytes:number;take(chunk:Uint8Array,done:number,total:number):void}>):Promise<SteadyEndV1>{
 const chunks=steadyChunksV1(ports,base,parts,input);
 try{
  for(;;){
   const next=await chunks.next();
   if(next.done)return next.value;
   input.take(next.value.chunk,next.value.done,next.value.total);
  }
 }finally{await chunks.return({state:"changed"});}
}
