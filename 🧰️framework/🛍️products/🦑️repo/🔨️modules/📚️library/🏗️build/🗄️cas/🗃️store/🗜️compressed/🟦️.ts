import {createHash,randomUUID} from "node:crypto";
import {createReadStream} from "node:fs";
import {lstat,mkdir,open,readFile,unlink,type FileHandle} from "node:fs/promises";
import {join} from "node:path";
import {writeCasChunkV1} from "../✍️write/🟦️.ts";
import {casCompressedMarkV1,casPieceEncoderV1,createCasPiecePoolV1} from "./🍎️pieces.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🗜️ The numbers of the compressed form. @see ./🧬️schema/🔣️.json */
export const CAS_COMPRESSED_POLICY_V1=Object.freeze(schema.definitions.Policy.const);

/** ✍️ A file of a store that is being written under a temporary name: `write` takes the content in order, `close` ends it and answers the form it has, `discard` closes and removes it. The file may take its place in the store only after `close`. */
export interface CasTargetV1{
 write(chunk:Uint8Array,signal?:AbortSignal):Promise<void>;
 close(digest:()=>string):Promise<"plain"|"compressed">;
 discard():Promise<void>;
 /** 📏️ The bytes this file has put on the disk so far. */
 taken():number;
}

/** 🗜️ Opens the files a store writes. One that compresses decides by the size and by the first piece; every other one, and every other system, writes plain. */
export interface CasTargetsV1{
 open(path:string,size?:number):Promise<CasTargetV1>;
 /** 🔮️ The bytes a file of `size` is expected to take: its plain size until enough files were compressed to know better, then what they took on average with a margin; the store admits the rest once a file takes more. */
 expected(size:number):number;
 stats():Readonly<{compressed:number;plain:number;contentBytes:number;heldBytes:number}>;
 close():Promise<void>;
}

const sentence=(key:keyof typeof schema.texts,variables:Readonly<Record<string,string>>={}):string=>(["en","de"] as const).map(language=>schema.texts[key][language].replace(/\{([a-z]+)\}/gu,(_,name:string)=>variables[name]??"?")).join(" / ");

/** 📣️ One line in both languages about what a store wrote so far. */
export const casTargetsTextV1=(stats:ReturnType<CasTargetsV1["stats"]>):string=>sentence("told",{compressed:String(stats.compressed),plain:String(stats.plain),content:String(Math.round(stats.contentBytes/1e6)),held:String(Math.round(stats.heldBytes/1e6))});

async function plainTargetV1(path:string,counted:(bytes:number)=>void=()=>{}):Promise<CasTargetV1>{
 const handle=await open(path,"wx",0o600);let bytes=0;
 return{
  async write(chunk,signal){await writeCasChunkV1(handle,chunk,signal);bytes+=chunk.byteLength;},
  async close(){await handle.close();counted(bytes);return"plain";},
  async discard(){await handle.close().catch(()=>undefined);await unlink(path).catch(()=>undefined);},
  taken:()=>bytes,
 };
}

/** 📄️ The targets of a store that keeps every file plain. */
export function createPlainCasTargetsV1():CasTargetsV1{
 let plain=0,bytes=0;
 return Object.freeze<CasTargetsV1>({open:path=>plainTargetV1(path,size=>{plain++;bytes+=size;}),expected:size=>size,stats:()=>({compressed:0,plain,contentBytes:bytes,heldBytes:bytes}),close:async()=>{}});
}

const digestOf=async(path:string):Promise<string>=>{const hash=createHash("sha256");for await(const chunk of createReadStream(path))hash.update(chunk as Uint8Array);return hash.digest("hex");};

/** 🗜️ The targets of a store on a file system that holds compressed files (APFS): the content is compressed before it is written, so the disk sees only the compressed bytes. A closed file has been read back and compared. One trial file below `root` decides once whether the volume can do it; where it cannot, `say` gets one line and every file is plain.
 * @see ./🧪️tests/🐍️.py */
export async function createCompressedCasTargetsV1(options:Readonly<{root:string;say?:(line:string)=>void;workers?:number;mark?:typeof casCompressedMarkV1}>):Promise<CasTargetsV1>{
 const {pieceBytes,batchPieces,inFlightBatches,minimumBytes,maximumBytes,maximumPercent,expectedAfterFiles,expectedPercent}=CAS_COMPRESSED_POLICY_V1,say=options.say??(()=>{}),plain=createPlainCasTargetsV1();
 const refuse=(reason:string):CasTargetsV1=>{say(sentence("unsupported",{root:options.root,reason}));return plain;};
 const encode=await casPieceEncoderV1(),attributes=await (options.mark??casCompressedMarkV1)();
 if(encode===undefined||attributes===undefined)return refuse(process.platform);
 const pool=createCasPiecePoolV1(encode,options.workers);let trusted=true,trying=true,compressed=0,contentBytes=0,heldBytes=0;

 const compressedTarget=async(path:string,size:number):Promise<CasTargetV1>=>{
  const file=await open(path,"wx",0o600);let fork:FileHandle;
  try{fork=await open(path+"/..namedfork/rsrc","w");}catch(error){await file.close();await unlink(path).catch(()=>undefined);throw error;}
  const count=Math.ceil(size/pieceBytes),table=Buffer.alloc((count+1)*4),batches:Promise<Uint8Array[]>[]=[];
  let at=table.length,piece=0,buffer=new Uint8Array(Math.min(size,pieceBytes*batchPieces)),held=0,taken=0;table.writeUInt32LE(at,0);
  const settleOne=async(signal?:AbortSignal):Promise<void>=>{
   const pieces=await batches.shift()!,whole=Buffer.concat(pieces);
   for(let offset=0;offset<whole.length;){signal?.throwIfAborted();const {bytesWritten}=await fork.write(whole,offset,whole.length-offset,at+offset);if(!(bytesWritten>0))throw Object.assign(Error("the resource fork takes no bytes"),{code:"EIO",syscall:"write"});offset+=bytesWritten;}
   for(const row of pieces){at+=row.length;piece++;if(at>0xffffffff||piece>count)throw Object.assign(Error("the compressed file outgrows its table"),{code:"EFBIG",syscall:"write"});table.writeUInt32LE(at,piece*4);}
  };
  const flush=():void=>{if(held===0)return;batches.push(pool.compress(buffer.subarray(0,held)));buffer=new Uint8Array(Math.min(Math.max(size-taken,1),pieceBytes*batchPieces));held=0;};
  return{
   async write(chunk,signal){
    for(let offset=0;offset<chunk.byteLength;){
     signal?.throwIfAborted();
     if(taken>=size)throw Object.assign(Error("more content than announced"),{code:"EFBIG",syscall:"write"});
     const part=Math.min(chunk.byteLength-offset,buffer.length-held,size-taken);buffer.set(chunk.subarray(offset,offset+part),held);held+=part;taken+=part;offset+=part;
     if(held===buffer.length){flush();while(batches.length>=inFlightBatches)await settleOne(signal);}
    }
   },
   async close(digest){
    flush();while(batches.length>0)await settleOne();
    if(taken!==size||piece!==count)throw Object.assign(Error("less content than announced"),{code:"EIO",syscall:"write"});
    for(let offset=0;offset<table.length;){const {bytesWritten}=await fork.write(table,offset,table.length-offset,offset);if(!(bytesWritten>0))throw Object.assign(Error("the resource fork takes no bytes"),{code:"EIO",syscall:"write"});offset+=bytesWritten;}
    await fork.close();
    const marked=attributes.mark(file.fd,size);await file.close();
    if(!marked||(await lstat(path)).size!==size||await digestOf(path)!==digest()){trusted=false;if(!trying)say(sentence("mismatch"));throw Object.assign(Error("a compressed file does not read back"),{code:"EIO",syscall:"read"});}
    compressed++;contentBytes+=size;heldBytes+=(await lstat(path)).blocks*512;return"compressed";
   },
   async discard(){await Promise.allSettled(batches);await fork.close().catch(()=>undefined);await file.close().catch(()=>undefined);await unlink(path).catch(()=>undefined);},
   taken:()=>at,
  };
 };

 const folder=join(options.root,"v1","t"),trial=join(folder,`compressed-${process.pid}-${randomUUID().slice(0,12)}`),sample=new Uint8Array(3*pieceBytes+1).map((_,index)=>index>pieceBytes?index%7:index*index>>3);
 try{
  await mkdir(folder,{recursive:true});const target=await compressedTarget(trial,sample.length);
  try{await target.write(sample);await target.close(()=>createHash("sha256").update(sample).digest("hex"));}catch(error){await target.discard();throw error;}
  const back=await readFile(trial),flags=(await lstat(trial)).blocks*512;await unlink(trial);
  if(Buffer.compare(back,sample)!==0||flags>=sample.length)throw Error("the trial file is not compressed");
 }catch(error){await unlink(trial).catch(()=>undefined);await pool.close();return refuse(String((error as NodeJS.ErrnoException).code??(error as Error).message));}
 trying=false;compressed=0;contentBytes=0;heldBytes=0;

 return Object.freeze<CasTargetsV1>({
  async open(path,size){
   if(!trusted||size===undefined||size<minimumBytes||size>maximumBytes)return plain.open(path);
   const first=new Uint8Array(pieceBytes);let held=0,target:CasTargetV1|undefined,ended=false;
   const choose=async():Promise<CasTargetV1>=>{
    const head=first.subarray(0,held),[row]=await pool.compress(head.slice());
    target=held===pieceBytes&&row!==undefined&&row.length*100<=held*maximumPercent?await compressedTarget(path,size):await plain.open(path);
    await target.write(head);return target;
   };
   return{
    async write(chunk,signal){
     if(target!==undefined)return target.write(chunk,signal);
     const part=Math.min(chunk.byteLength,pieceBytes-held);first.set(chunk.subarray(0,part),held);held+=part;
     if(held===pieceBytes){const chosen=await choose();if(part<chunk.byteLength)await chosen.write(chunk.subarray(part),signal);}
    },
    async close(digest){ended=true;return(target??await choose()).close(digest);},
    async discard(){if(target!==undefined)await target.discard();else if(!ended)await unlink(path).catch(()=>undefined);},
    taken:()=>target?.taken()??0,
   };
  },
  expected:size=>!trusted||size<minimumBytes||size>maximumBytes||compressed<expectedAfterFiles?size:Math.min(size,Math.ceil(size*heldBytes/contentBytes*expectedPercent/100)),
  stats:()=>{const rest=plain.stats();return{compressed,plain:rest.plain,contentBytes:contentBytes+rest.contentBytes,heldBytes:heldBytes+rest.heldBytes};},
  close:()=>pool.close(),
 });
}
