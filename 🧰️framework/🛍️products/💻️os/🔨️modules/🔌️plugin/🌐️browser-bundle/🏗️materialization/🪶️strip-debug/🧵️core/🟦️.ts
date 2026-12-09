/** 🧵️ Streams metadata stripping of a core WebAssembly module without buffering its sections. */
import {randomBytes} from "node:crypto";
import {open,rename,rm} from "node:fs/promises";
import {basename,dirname,join} from "node:path";

const CHUNK=64*1024,HEADER=Buffer.from([0,97,115,109,1,0,0,0]);

/** 🪶️ Removes Binaryen debug and producer metadata while preserving every other section byte-for-byte. */
export async function stripCoreMetadataV1(input:string,output:string,{signal}:{signal?:AbortSignal}={}):Promise<void>{
 const source=await open(input,"r"),temporary=join(dirname(output),`.${basename(output)}.${randomBytes(12).toString("hex")}.tmp`);
 let destination:Awaited<ReturnType<typeof open>>|undefined,created=false;
 try{
  signal?.throwIfAborted();
  const original=await source.stat();
  if(!original.isFile())throw Error("WebAssembly core must be a regular file");
  const size=original.size,buffer=Buffer.allocUnsafe(CHUNK);
  let position=0;
  const read=async(length:number):Promise<Buffer>=>{
   signal?.throwIfAborted();
   if(length>CHUNK||position+length>size)throw Error("Truncated WebAssembly core");
   const bytes=Buffer.allocUnsafe(length);let offset=0;
   while(offset<length){const next=await source.read(bytes,offset,length-offset,position+offset);if(next.bytesRead===0)throw Error("Truncated WebAssembly core");offset+=next.bytesRead;signal?.throwIfAborted();}
   position+=length;return bytes;
  };
  const integer=async(limit:number):Promise<{value:number;bytes:Buffer}>=>{
   let value=0;const encoded:number[]=[];
   for(let i=0;i<5;i++){
    if(position>=limit)throw Error("Truncated WebAssembly integer");
    const byte=(await read(1))[0]!;encoded.push(byte);
    if(i===4&&(byte&0xf0)!==0)throw Error("WebAssembly integer overflow");
    value+=(byte&0x7f)*2**(7*i);
    if(!(byte&0x80))return{value,bytes:Buffer.from(encoded)};
   }
   throw Error("WebAssembly integer overflow");
  };
  const write=async(bytes:Uint8Array)=>{let offset=0;while(offset<bytes.length){signal?.throwIfAborted();const result=await destination!.write(bytes,offset,bytes.length-offset);if(result.bytesWritten===0)throw Error("Cannot write WebAssembly core");offset+=result.bytesWritten;}};
  if(size<HEADER.length||!(await read(HEADER.length)).equals(HEADER))throw Error("Invalid WebAssembly core header");
  destination=await open(temporary,"wx",0o600);created=true;await write(HEADER);
  while(position<size){
   const id=(await read(1))[0]!;
   if(id>13)throw Error("Invalid WebAssembly section id");
   const length=await integer(size),end=position+length.value;
   if(end>size)throw Error("Truncated WebAssembly section");
   let keep=true;
   if(id===0){
    const name=await integer(end);
    if(name.value>end-position)throw Error("Truncated WebAssembly custom section name");
    const decoder=new TextDecoder("utf-8",{fatal:true}),first=await read(Math.min(name.value,CHUNK)),prefix=first.toString("latin1",0,Math.min(first.length,16));
    keep=!(prefix.startsWith(".debug")||["name","producers","sourceMappingURL"].some(value=>name.value===value.length&&prefix===value));
    if(keep){await write(Buffer.from([id]));await write(length.bytes);await write(name.bytes);await write(first);}
    decoder.decode(first,{stream:true});let remaining=name.value-first.length;
    while(remaining){const part=await read(Math.min(remaining,CHUNK));remaining-=part.length;decoder.decode(part,{stream:true});if(keep)await write(part);}
    decoder.decode();
   }else{await write(Buffer.from([id]));await write(length.bytes);}
   if(!keep)position=end;
   while(position<end){signal?.throwIfAborted();const count=Math.min(end-position,CHUNK),readResult=await source.read(buffer,0,count,position);if(readResult.bytesRead===0)throw Error("Truncated WebAssembly section");position+=readResult.bytesRead;await write(buffer.subarray(0,readResult.bytesRead));}
  }
  const final=await source.stat();
  if(final.size!==original.size||final.mtimeMs!==original.mtimeMs||final.ino!==original.ino)throw Error("WebAssembly input changed during stripping");
  signal?.throwIfAborted();await destination.close();destination=undefined;await source.close();signal?.throwIfAborted();await rename(temporary,output);
 }catch(error){await destination?.close().catch(()=>{});await source.close().catch(()=>{});if(created)await rm(temporary,{force:true}).catch(()=>{});throw error;}
}
