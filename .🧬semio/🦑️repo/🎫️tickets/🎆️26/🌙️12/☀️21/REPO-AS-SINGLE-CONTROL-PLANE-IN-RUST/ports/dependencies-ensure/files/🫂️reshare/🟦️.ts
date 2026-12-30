import{constants,existsSync,readdirSync,statSync}from"node:fs";
import{chmod,copyFile,lstat,open,readdir,rename,rm,utimes}from"node:fs/promises";
import{dirname,join}from"node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🧬️ The schema-owned bounds of resharing. */
export const reshareProtocolV1=schema.$defs.Protocol.const;

/** 🤲️ The newest other generations beside `directory` that hold an installed tree. */
export function reshareDonorsV1(directory:string):readonly string[]{
 const container=dirname(directory);
 return readdirSync(container,{withFileTypes:true}).map(entry=>join(container,entry.name)).filter(path=>path!==directory&&existsSync(join(path,"node_modules"))).map(path=>({path,at:statSync(path).mtimeMs})).sort((left,right)=>right.at-left.at).slice(0,reshareProtocolV1.donors).map(row=>row.path);
}

async function sameBytes(left:string,right:string,bytes:number):Promise<boolean>{
 const first=await open(left,"r");
 try{
  const second=await open(right,"r");
  try{
   const size=Math.min(reshareProtocolV1.chunkBytes,bytes),one=Buffer.allocUnsafe(size),two=Buffer.allocUnsafe(size);
   for(let at=0;at<bytes;){
    const{bytesRead}=await first.read(one,0,size,at);
    if(bytesRead===0||(await second.read(two,0,bytesRead,at)).bytesRead!==bytesRead||!one.subarray(0,bytesRead).equals(two.subarray(0,bytesRead)))return false;
    at+=bytesRead;
   }
   return true;
  }finally{await second.close();}
 }finally{await first.close();}
}

/** 🫂️ Replaces every file under `unit` of `directory` that a donor holds byte for byte at the same path by a copy-on-write clone of the donor's file, with its own mode and times, so a tree written anew from an archive shares its blocks again. A file that cannot be shared stays as it is.
 * @see ./🧪️tests/🔣️.json */
export async function reshareRestoredUnitV1(directory:string,unit:string,donors:readonly string[],check:()=>void):Promise<Readonly<{files:number;bytes:number}>>{
 let files=0,bytes=0;
 const walk=async(relative:string):Promise<void>=>{
  check();
  const path=join(directory,relative),facts=await lstat(path);
  if(facts.isDirectory()){for(const name of await readdir(path))await walk(join(relative,name));return;}
  if(!facts.isFile()||facts.size===0||facts.nlink!==1)return;
  for(const donor of donors){
   const source=join(donor,relative),held=await lstat(source).catch(()=>undefined);
   if(!held?.isFile()||held.size!==facts.size||!await sameBytes(source,path,facts.size).catch(()=>false))continue;
   const temporary=path+reshareProtocolV1.temporarySuffix;
   try{
    await copyFile(source,temporary,constants.COPYFILE_FICLONE_FORCE);
    await chmod(temporary,facts.mode&0o7777);
    await utimes(temporary,facts.atime,facts.mtime);
    await rename(temporary,path);
    files++;bytes+=facts.size;
   }catch{await rm(temporary,{force:true});}
   return;
  }
 };
 await walk(unit);
 return Object.freeze({files,bytes});
}
