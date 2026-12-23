import {createReadStream,createWriteStream} from "node:fs";
import {lstat,open,stat,unlink} from "node:fs/promises";
import {pipeline} from "node:stream/promises";
import {constants as zlibConstants,createDeflateRaw,createInflateRaw} from "node:zlib";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {refuseBuildV1} from "../../📖️texts/🟦️.ts";

/** 🗜️ The suffix, header and thresholds of a packed object. @see ./🧬️schema/🔣️.json */
export const CAS_PACKED_POLICY_V1=Object.freeze(schema.definitions.Policy.const);

/** 🧱️ One object as it lies on disk: the file, the bytes it takes and whether it is packed. */
export type CasStoredV1=Readonly<{path:string;size:number;mtimeMs:number;nlink:number;packed:boolean}>;

/** 🛤️ Where the packed form of the object at `path` lies. */
export const casPackedPathV1=(path:string):string=>path+CAS_PACKED_POLICY_V1.suffix;

/** 🏷️ The digest a file of a shard stands for, whichever form it holds. */
export const casDigestOfNameV1=(shard:string,name:string):string=>shard+(name.endsWith(CAS_PACKED_POLICY_V1.suffix)?name.slice(0,-CAS_PACKED_POLICY_V1.suffix.length):name);

const stored=async(path:string,packed:boolean):Promise<CasStoredV1|undefined>=>{
 try{const info=await stat(path);return info.isFile()?{path,size:info.size,mtimeMs:info.mtimeMs,nlink:info.nlink,packed}:undefined;}
 catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error;}
};

/** 🔎️ The stored form of the object whose raw path is `path`, the raw one first; `undefined` when neither exists. */
export async function casStoredV1(path:string):Promise<CasStoredV1|undefined>{
 return await stored(path,false)??await stored(casPackedPathV1(path),true);
}

/** 📏️ The logical size a packed file declares; `undefined` when it is absent or not a packed object. */
export async function casPackedSizeV1(path:string):Promise<number|undefined>{
 let handle;try{handle=await open(path,"r");}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error;}
 try{
  const header=Buffer.alloc(CAS_PACKED_POLICY_V1.headerBytes),{bytesRead}=await handle.read(header,0,header.length,0);
  if(bytesRead!==header.length||header.toString("latin1",0,4)!==CAS_PACKED_POLICY_V1.magic)return undefined;
  const size=Number(header.readBigUInt64LE(4));return Number.isSafeInteger(size)?size:undefined;
 }finally{await handle.close();}
}

/** 🗜️ Writes the packed form of the `size` bytes at `source` to the new file `target` and answers its size; `undefined`, leaving no file, when packing does not save enough to be worth it. */
export async function packCasFileV1(source:string,target:string,size:number,signal?:AbortSignal):Promise<number|undefined>{
 if(size<CAS_PACKED_POLICY_V1.minimumBytes)return undefined;
 const header=Buffer.alloc(CAS_PACKED_POLICY_V1.headerBytes);header.write(CAS_PACKED_POLICY_V1.magic,"latin1");header.writeBigUInt64LE(BigInt(size),4);
 let kept=false;
 try{
  const output=createWriteStream(target,{flags:"wx",mode:0o600});output.write(header);
  await pipeline(createReadStream(source),createDeflateRaw({level:CAS_PACKED_POLICY_V1.level,memLevel:zlibConstants.Z_DEFAULT_MEMLEVEL}),output,{...signal===undefined?{}:{signal}});
  const packed=(await lstat(target)).size;
  if(packed*100>size*CAS_PACKED_POLICY_V1.maximumPercent)return undefined;
  kept=true;return packed;
 }finally{if(!kept)await unlink(target).catch(()=>undefined);}
}

/** 📤️ The content of a packed file as a stream; a damaged file (not packed, broken stream, other length than declared) throws after removing itself, so the next reader sees a miss. */
export async function* inflateCasFileV1(path:string):AsyncGenerator<Uint8Array>{
 const size=await casPackedSizeV1(path);
 const damaged=async():Promise<never>=>{await unlink(path).catch(()=>undefined);throw refuseBuildV1("failed","cas.packed-object-is-damaged");};
 if(size===undefined){await lstat(path);await damaged();}
 const source=createReadStream(path,{start:CAS_PACKED_POLICY_V1.headerBytes}),inflate=createInflateRaw();
 source.on("error",error=>inflate.destroy(error));source.pipe(inflate);
 let seen=0;
 try{for await(const chunk of inflate){seen+=(chunk as Buffer).byteLength;yield chunk as Buffer;}}
 catch(error){if((error as NodeJS.ErrnoException).code?.startsWith("Z_"))await damaged();throw error;}
 finally{source.destroy();inflate.destroy();}
 if(seen!==size)await damaged();
}

/** 📖️ The whole content of a packed file. */
export async function readCasPackedV1(path:string):Promise<Uint8Array<ArrayBuffer>>{
 const parts:Uint8Array[]=[];for await(const chunk of inflateCasFileV1(path))parts.push(chunk);
 return new Uint8Array(Buffer.concat(parts));
}
