import {constants,type BigIntStats} from "node:fs";
import {lstat,open} from "node:fs/promises";
import type {BuildGraphModuleAuthorityV1} from "../../📋️model/🟦️.ts";

type AuthorityPrecheckV1=Readonly<{
 maximumBytes:number;chunkBytes:number;version:number;module:BuildGraphModuleAuthorityV1;check:()=>void;
}>;

function sameReceipt(left:BigIntStats,right:BigIntStats):boolean{
 return right.isFile()&&left.dev===right.dev&&left.ino===right.ino&&left.size===right.size&&left.mtimeNs===right.mtimeNs&&left.ctimeNs===right.ctimeNs;
}

function matchesHeader(source:string,options:AuthorityPrecheckV1):boolean{
 try{
  const receipt=JSON.parse(source);
  return receipt?.version===options.version&&receipt?.module?.implementation===options.module.implementation&&receipt?.module?.publication===options.module.publication;
 }catch(error){if(error instanceof SyntaxError)return false;throw error;}
}

async function selectedReceiptCandidate(path:string,options:AuthorityPrecheckV1):Promise<boolean>{
 const {maximumBytes,chunkBytes,check,version,module:{implementation,publication}}=options;
 const prefix=Buffer.from(JSON.stringify({version,module:{implementation,publication}}).slice(0,-1)+",");
 check();
 try{
  const before=await lstat(path,{bigint:true});
  check();
  if(!before.isFile()||before.size>BigInt(maximumBytes))return false;
  const file=await open(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0));
  try{
   const opened=await file.stat({bigint:true});
   check();
   if(!sameReceipt(before,opened))return false;
   const read=async(bytes:Buffer,offset:number)=>{
    while(offset<bytes.length){
     const row=await file.read(bytes,offset,Math.min(chunkBytes,bytes.length-offset),offset);
     check();
     if(row.bytesRead===0)return false;
     offset+=row.bytesRead;
    }
    return true;
   };
   const head=Buffer.allocUnsafe(Math.min(prefix.length,Number(before.size)));
   if(!await read(head,0))return false;
   if(!head.equals(prefix)){
    const bytes=Buffer.allocUnsafe(Number(before.size));
    head.copy(bytes);
    if(!await read(bytes,head.length)||!matchesHeader(bytes.toString("utf8"),options))return false;
   }
   const final=await file.stat({bigint:true}),named=await lstat(path,{bigint:true});
   check();
   return sameReceipt(before,final)&&sameReceipt(before,named);
  }finally{await file.close();}
 }catch(error){
  check();
  const code=(error as NodeJS.ErrnoException).code;
  if(code==="ENOENT"||code==="ENOTDIR"||code==="ELOOP")return false;
  throw error;
 }
}

/** 🪪️ Checks the receipt's version and producer under the selected reader before asking for inventory. Matching bytes still require complete graph authentication. */
export async function withSelectedGraphAuthorityV1<T>(path:string,options:AuthorityPrecheckV1,authenticate:()=>T|Promise<T>):Promise<T|undefined>{
 if(!await selectedReceiptCandidate(path,options))return undefined;
 options.check();
 return authenticate();
}
