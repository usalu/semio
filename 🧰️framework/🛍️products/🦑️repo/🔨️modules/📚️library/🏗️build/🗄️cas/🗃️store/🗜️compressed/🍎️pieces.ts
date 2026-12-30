import {fileURLToPath} from "node:url";
import {isMainThread,parentPort,Worker,workerData} from "node:worker_threads";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const POLICY=schema.definitions.Policy.const,MARK="semio-cas-compressed-pieces-v1";

type EncoderV1=(content:Uint8Array)=>Uint8Array[];
type AttributesV1=Readonly<{mark(descriptor:number,size:number):boolean}>;

/** 🧩️ Compresses the pieces of `content` one after the other on the calling thread through the system library of macOS; `undefined` where it does not exist.
 * @see https://developer.apple.com/documentation/compression */
export async function casPieceEncoderV1():Promise<EncoderV1|undefined>{
 if(process.platform!=="darwin"||process.versions.bun===undefined)return undefined;
 try{
  const {dlopen,FFIType}=await import("bun:ffi"),{symbols}=dlopen("/usr/lib/libcompression.dylib",{compression_encode_buffer:{args:[FFIType.ptr,FFIType.u64,FFIType.ptr,FFIType.u64,FFIType.ptr,FFIType.i32],returns:FFIType.u64},compression_encode_scratch_buffer_size:{args:[FFIType.i32],returns:FFIType.u64}});
  const scratch=new Uint8Array(Number(symbols.compression_encode_scratch_buffer_size(POLICY.algorithm))),room=new Uint8Array(POLICY.pieceBytes);
  return content=>{
   const pieces:Uint8Array[]=[];
   for(let at=0;at<content.length;at+=POLICY.pieceBytes){
    const piece=content.subarray(at,at+POLICY.pieceBytes),length=Number(symbols.compression_encode_buffer(room,piece.length,piece,piece.length,scratch,POLICY.algorithm));
    if(length>0&&length<piece.length)pieces.push(room.slice(0,length));
    else{const plain=new Uint8Array(piece.length+1);plain[0]=POLICY.plainMark;plain.set(piece,1);pieces.push(plain);}
   }
   return pieces;
  };
 }catch{return undefined;}
}

/** 🏷️ Turns an open, empty file with a finished resource fork into a compressed one of `size` plain bytes; `undefined` where the system has no such call. */
export async function casCompressedMarkV1():Promise<AttributesV1|undefined>{
 if(process.platform!=="darwin"||process.versions.bun===undefined)return undefined;
 try{
  const {dlopen,FFIType}=await import("bun:ffi"),{symbols}=dlopen("/usr/lib/libSystem.B.dylib",{fsetxattr:{args:[FFIType.i32,FFIType.ptr,FFIType.ptr,FFIType.u64,FFIType.u32,FFIType.i32],returns:FFIType.i32},fchflags:{args:[FFIType.i32,FFIType.u32],returns:FFIType.i32}});
  const name=Buffer.from(POLICY.attribute+"\0"),SHOW_COMPRESSION=0x20;
  return Object.freeze({mark(descriptor:number,size:number):boolean{
   const header=Buffer.alloc(16);header.writeUInt32LE(POLICY.magic,0);header.writeUInt32LE(POLICY.type,4);header.writeBigUInt64LE(BigInt(size),8);
   return symbols.fsetxattr(descriptor,name,header,header.length,0,SHOW_COMPRESSION)===0&&symbols.fchflags(descriptor,POLICY.flag)===0;
  }});
 }catch{return undefined;}
}

type JobV1=Readonly<{content:Uint8Array;settle:(pieces:Uint8Array[])=>void}>;
type SlotV1={worker:Worker;ready:boolean;dead:boolean;flying:Map<number,JobV1>};

/** 🧵️ Compresses batches on worker threads, so that the loop of a server stays free; a batch whose worker is not there (yet, or any more) is compressed on the calling thread, with the same result. */
export function createCasPiecePoolV1(encode:EncoderV1,count:number=POLICY.workers):Readonly<{compress(content:Uint8Array):Promise<Uint8Array[]>;stats():Readonly<{workers:number;threaded:number;inline:number}>;close():Promise<void>}>{
 const slots:SlotV1[]=[];let sequence=0,threaded=0,inline=0;
 const lose=(slot:SlotV1):void=>{if(slot.dead)return;slot.dead=true;for(const job of slot.flying.values()){inline++;job.settle(encode(job.content));}slot.flying.clear();};
 for(let index=0;index<count;index++)try{
  const worker=new Worker(fileURLToPath(import.meta.url),{workerData:{[MARK]:true}}),slot:SlotV1={worker,ready:false,dead:false,flying:new Map()};
  worker.unref();
  worker.on("message",(message:{ready?:true;id?:number;pieces?:Uint8Array[]})=>{
   if(message.ready===true){slot.ready=true;return;}
   const job=slot.flying.get(message.id!);if(job===undefined)return;slot.flying.delete(message.id!);
   if(message.pieces===undefined){inline++;job.settle(encode(job.content));}else job.settle(message.pieces);
  });
  worker.on("error",()=>lose(slot));worker.on("exit",()=>lose(slot));slots.push(slot);
 }catch{}
 return Object.freeze({
  compress(content:Uint8Array):Promise<Uint8Array[]>{
   const slot=slots.filter(row=>row.ready&&!row.dead).sort((left,right)=>left.flying.size-right.flying.size)[0];
   if(slot===undefined){inline++;return Promise.resolve(encode(content));}
   return new Promise(settle=>{const id=++sequence;threaded++;slot.flying.set(id,{content,settle});try{slot.worker.postMessage({id,content});}catch{slot.flying.delete(id);inline++;settle(encode(content));}});
  },
  stats:()=>({workers:slots.filter(slot=>slot.ready&&!slot.dead).length,threaded,inline}),
  async close():Promise<void>{for(const slot of slots){lose(slot);await slot.worker.terminate().catch(()=>0);}},
 });
}

if(!isMainThread&&(workerData as {[MARK]?:boolean}|null)?.[MARK]===true&&parentPort!==null){
 const port=parentPort,encode=await casPieceEncoderV1();
 port.on("message",(message:{id:number;content:Uint8Array})=>port.postMessage({id:message.id,...encode===undefined?{}:{pieces:encode(message.content)}}));
 port.postMessage({ready:true});
}
