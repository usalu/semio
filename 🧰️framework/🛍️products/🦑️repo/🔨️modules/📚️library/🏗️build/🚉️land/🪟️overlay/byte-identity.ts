import {randomBytes} from "node:crypto";
import {constants,lstatSync,rmSync,type BigIntStats} from "node:fs";
import {chmod,copyFile,open,rename,utimes} from "node:fs/promises";
import {dirname,join} from "node:path";
import {profileMarkV1} from "../../⏱️profile/🟨️.mjs";
import {snapshotWorkerReplyV1} from "../../📸️snapshot/🚪️worker/🟦️.ts";
import schema from "../../📸️snapshot/🪟️copy/🧬️schema/overlay-bytes.json" with {type:"json"};
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

const protocol=schema.definitions.Protocol.const;
const stat=(path:string)=>lstatSync(path,{bigint:true,throwIfNoEntry:false});
const same=(first:BigIntStats|undefined,last:BigIntStats|undefined):boolean=>first===undefined||last===undefined
 ?first===last
 :first.dev===last.dev&&first.ino===last.ino&&first.ctimeNs===last.ctimeNs&&first.mtimeNs===last.mtimeNs
   &&first.mode===last.mode&&first.size===last.size&&first.nlink===last.nlink;
const ownDirectory=(path:string,status:BigIntStats|undefined):boolean=>{
 const current=stat(path);
 return current?.isDirectory()===true&&current.dev===status?.dev&&current.ino===status?.ino;
};
const changed=()=>refuseBuildV1("failed","land.overlay-file-changed-during-refresh");

async function equalFiles(from:string,to:string,source:BigIntStats,target:BigIntStats,buffers:readonly [Buffer,Buffer],signal?:AbortSignal):Promise<boolean>{
 const flags=constants.O_RDONLY|(constants.O_NONBLOCK??0)|(constants.O_NOFOLLOW??0);
 const left=await open(from,flags);
 try{
  const right=await open(to,flags);
  try{
   if(!same(source,await left.stat({bigint:true}))||!same(target,await right.stat({bigint:true})))throw changed();
   const [a,b]=buffers;
   let equal=true,remaining=source.size;
   while(remaining>0n){
    signal?.throwIfAborted();
    const length=remaining>BigInt(a.length)?a.length:Number(remaining);
    const read=async(file:typeof left,buffer:Buffer)=>{
     for(let offset=0;offset<length;){
      const {bytesRead}=await file.read(buffer,offset,length-offset,null);
      if(!bytesRead)throw changed();
      offset+=bytesRead;
     }
    };
    await Promise.all([read(left,a),read(right,b)]);
    if(!a.subarray(0,length).equals(b.subarray(0,length))){equal=false;break;}
    remaining-=BigInt(length);
   }
   if(!same(source,await left.stat({bigint:true}))||!same(target,await right.stat({bigint:true})))throw changed();
   return equal;
  }finally{await right.close();}
 }finally{await left.close();}
}

/** 📝️ Refreshes a regular file through a private sibling, preserving mode and the observed source time. */
export async function publishOverlayFileV1(from:string,to:string,signal?:AbortSignal,observed=stat(from),expected=stat(to)):Promise<void>{
 signal?.throwIfAborted();
 if(observed?.isFile()!==true)throw changed();
 const parent=dirname(to),original=stat(parent);
 if(original?.isDirectory()!==true)throw changed();
 const temporary=join(parent,".land-"+randomBytes(8).toString("hex"));
 let exists=false;
 try{
  await copyFile(from,temporary,constants.COPYFILE_FICLONE|constants.COPYFILE_EXCL);
  exists=true;
  if(process.platform!=="win32")await chmod(temporary,Number(observed.mode&0o7777n));
  await utimes(temporary,Number(observed.atimeNs)/1e9,Number(observed.mtimeNs)/1e9);
  signal?.throwIfAborted();
  if(!ownDirectory(parent,original)||!same(observed,stat(from))||!same(expected,stat(to)))throw changed();
  if(expected?.isDirectory())rmSync(to,{recursive:true});
  await rename(temporary,to);
  exists=false;
 }finally{if(exists&&ownDirectory(parent,original))rmSync(temporary,{force:true});}
}

type Pair={path:string;from:string;to:string;source:BigIntStats;target:BigIntStats};

/** 📦️ Compares metadata candidates in bounded cohorts under the current overlay writer. */
export function overlayFileBatchV1(sourceRoot:string,targetRoot:string,signal?:AbortSignal){
 const pairs:Pair[]=[];
 let entries=0,bytes=0,fallback:readonly [Buffer,Buffer]|undefined;
 const finish=async():Promise<void>=>{
  if(!pairs.length)return;
  signal?.throwIfAborted();
  const cohort=pairs.splice(0),paths=cohort.map(pair=>pair.path);
  bytes=0;
  const reply=await snapshotWorkerReplyV1(protocol,{version:1,source:sourceRoot,target:targetRoot,paths},signal);
  let matches:(boolean|null)[]|undefined;
  if(reply!==undefined){
   if(!reply||typeof reply!=="object"||Object.keys(reply).length!==2||!("version" in reply)||reply.version!==1
      ||!("matches" in reply)||!Array.isArray(reply.matches)||reply.matches.length!==paths.length
      ||!reply.matches.every(value=>typeof value==="boolean"||value===null))throw refuseBuildV1("invalid","land.invalid-overlay-comparison-response");
   matches=reply.matches;
   profileMarkV1("stage.overlay.native-byte-comparison",String(paths.length));
  }
  for(const [index,pair] of cohort.entries()){
   signal?.throwIfAborted();
   const {source,target,from,to}=pair;
   const equal=matches?.[index]??await equalFiles(from,to,source,target,fallback??=[Buffer.allocUnsafe(65536),Buffer.allocUnsafe(65536)],signal);
   if(!same(source,stat(from))||!same(target,stat(to)))throw changed();
   if(equal&&(process.platform==="win32"||(source.mode&0o7777n)===(target.mode&0o7777n)))continue;
   if(equal&&target.nlink===1n){
    const file=await open(to,constants.O_RDONLY|(constants.O_NOFOLLOW??0));
    try{
     if(!same(target,await file.stat({bigint:true}))||!same(source,stat(from)))throw changed();
     signal?.throwIfAborted();
     await file.chmod(Number(source.mode&0o7777n));
    }finally{await file.close();}
   }else await publishOverlayFileV1(from,to,signal,source,target);
  }
 };
 return {
  checkpoint():Promise<void>|undefined{
   if(pairs.length>=protocol.maximumFiles||bytes>=protocol.maximumRequestBytes-4096)return finish();
   if(++entries%512===0)return new Promise<void>(resolve=>setImmediate(resolve));
  },
  accept(path:string,from:string,to:string,source:BigIntStats,target:BigIntStats|undefined):boolean{
   if(target?.isFile()!==true||source.size!==target.size||source.mtimeNs-target.mtimeNs>=2000000n
      ||target.mtimeNs-source.mtimeNs>=2000000n)return false;
   bytes+=Buffer.byteLength(JSON.stringify(path))+1;
   pairs.push({path,from,to,source,target});return true;
  },
  finish,
 };
}
