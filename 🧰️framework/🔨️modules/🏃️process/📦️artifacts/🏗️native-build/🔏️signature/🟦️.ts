import {open,type FileHandle} from "node:fs/promises";
import {createHash} from "node:crypto";

const MH_MAGIC_64=0xfeedfacf,FAT_MAGIC=0xcafebabe,FAT_MAGIC_64=0xcafebabf,LC_CODE_SIGNATURE=0x1d,CPU_TYPE_ARM64=0x0100000c,CS_MAGIC_EMBEDDED_SIGNATURE=0xfade0cc0,MAXIMUM_COMMANDS=4096,MAXIMUM_SLICES=16;

/** 🔏️ Names why a Mach-O executable cannot be exec'd, or `undefined` when it can (or is no Mach-O file). macOS kills (SIGKILL, "load code signature error 4") an image whose `LC_CODE_SIGNATURE` blob is missing, truncated or zeroed, and every arm64 image must carry one, so a build output or publication that lost it is refused here instead of at launch. Reads only headers and the first 8 bytes of each signature; pure and cross-platform, the format is the one `codesign` and `otool -l` read.
 * @see https://github.com/apple-oss-distributions/xnu/blob/main/EXTERNAL_HEADERS/mach-o/loader.h */
export async function machOSignatureDefectV1(path:string):Promise<string|undefined>{
 const file=await open(path,"r");
 try{return await machOSignatureDefectOfV1(file);}finally{await file.close();}
}

/** 🔏️ The same verdict over an already open descriptor, which it leaves open. */
export async function machOSignatureDefectOfV1(file:FileHandle):Promise<string|undefined>{
 {
  const size=(await file.stat()).size,read=async(offset:number,length:number):Promise<Buffer|undefined>=>{if(offset<0||length<0||offset+length>size)return undefined;const buffer=Buffer.alloc(length),row=await file.read(buffer,0,length,offset);return row.bytesRead===length?buffer:undefined;};
  const head=await read(0,8);if(!head)return undefined;
  const slice=async(base:number,label:string):Promise<string|undefined>=>{
   const header=await read(base,32);if(!header||header.readUInt32LE(0)!==MH_MAGIC_64)return undefined;
   const arm64=header.readUInt32LE(4)===CPU_TYPE_ARM64,count=header.readUInt32LE(16),bytes=header.readUInt32LE(20);
   if(count>MAXIMUM_COMMANDS||bytes>size)return `${label}load commands exceed the file`;
   const commands=await read(base+32,bytes);if(!commands)return `${label}load commands exceed the file`;
   for(let at=0,index=0;index<count;index++){
    if(at+8>bytes)return `${label}load commands are truncated`;
    const command=commands.readUInt32LE(at),length=commands.readUInt32LE(at+4);
    if(length<8||at+length>bytes)return `${label}load command ${index} is malformed`;
    if(command===LC_CODE_SIGNATURE){
     if(length<16)return `${label}code signature command is malformed`;
     const offset=commands.readUInt32LE(at+8),span=commands.readUInt32LE(at+12),blob=await read(base+offset,8);
     if(!blob)return `${label}code signature lies beyond the end of the file`;
     if(blob.readUInt32BE(0)!==CS_MAGIC_EMBEDDED_SIGNATURE)return `${label}code signature blob is not a signature (magic 0x${blob.readUInt32BE(0).toString(16)}, a lost or zeroed region)`;
     const total=blob.readUInt32BE(4);
     return total<12||total>span?`${label}code signature blob length ${total} exceeds its ${span} byte region`:undefined;
    }
    at+=length;
   }
   return arm64?`${label}arm64 image carries no code signature`:undefined;
  };
  const magic=head.readUInt32BE(0);
  if(magic===FAT_MAGIC||magic===FAT_MAGIC_64){
   const wide=magic===FAT_MAGIC_64,stride=wide?32:20,count=head.readUInt32BE(4);
   if(count>MAXIMUM_SLICES)return "fat header names too many slices";
   const table=await read(8,count*stride);if(!table)return "fat header is truncated";
   for(let index=0;index<count;index++){
    const offset=wide?Number(table.readBigUInt64BE(index*stride+8)):table.readUInt32BE(index*stride+8),defect=await slice(offset,`slice ${index}: `);
    if(defect)return defect;
   }
   return undefined;
  }
  return await slice(0,"");
 }
}

/** 💾️ Makes a just-written artifact file durable and proves it is what was meant to be written: fsync, then a read-back of the exact extent against the expected digest and, for a Mach-O image, its signature. A short, failed or unchecked write (ENOSPC) leaves a hole of zeros that fails here, before the file can be renamed into place. Returns the defect or `undefined`. */
export async function durableArtifactDefectV1(file:FileHandle,expected:Readonly<{byteLength:number;sha256:string}>):Promise<string|undefined>{
 try{await file.sync();}catch(error){return `fsync failed: ${(error as Error).message}`;}
 const size=(await file.stat()).size;
 if(size!==expected.byteLength)return `written extent ${size} differs from the expected ${expected.byteLength} bytes`;
 const hash=createHash("sha256"),buffer=Buffer.allocUnsafe(65536);
 for(let offset=0;offset<size;){const row=await file.read(buffer,0,Math.min(buffer.length,size-offset),offset);if(!row.bytesRead)return `read-back stopped at ${offset} of ${size} bytes`;hash.update(buffer.subarray(0,row.bytesRead));offset+=row.bytesRead;}
 if(hash.digest("hex")!==expected.sha256)return "read-back digest differs from the expected digest";
 return machOSignatureDefectOfV1(file);
}
