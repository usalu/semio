import { randomUUID } from "node:crypto";
import { link,lstat,open,unlink } from "node:fs/promises";
import { constants } from "node:fs";

/** 🔏 Publishes a new proof only while its caller's verification scope remains valid. */
export async function publishBimProofV1(path,bytes,verify,signal){
 signal?.throwIfAborted();
 if(!Buffer.isBuffer(bytes)||typeof verify!=="function")throw Error("Exact proof bytes and verifier required");
 const content=Buffer.from(bytes),temporary=path+"."+randomUUID()+".tmp";
 const staged=await open(temporary,constants.O_WRONLY|constants.O_CREAT|constants.O_EXCL|(constants.O_NOFOLLOW??0),0o600);
 const identity=await staged.stat({bigint:true});
 const removeOwned=async(name)=>{const entry=await lstat(name,{bigint:true}).catch(error=>{if(error.code==="ENOENT")return undefined;throw error;});if(entry&&entry.dev===identity.dev&&entry.ino===identity.ino)await unlink(name);};
 let ready=false;
 try{await staged.writeFile(content,{signal});ready=true;}finally{await staged.close();if(!ready)await removeOwned(temporary);}
 let published=false;
 const checkBytes=async(name)=>{
  const file=await open(name,constants.O_RDONLY|(constants.O_NOFOLLOW??0));
  try{
   const before=await file.stat({bigint:true});
   if(!before.isFile()||before.dev!==identity.dev||before.ino!==identity.ino||before.size!==BigInt(content.length))throw Error("Published proof bytes changed");
   const actual=Buffer.alloc(content.length+1);let offset=0;
   while(offset<actual.length){signal?.throwIfAborted();const read=await file.read(actual,offset,actual.length-offset,offset);if(!read.bytesRead)break;offset+=read.bytesRead;}
   const after=await file.stat({bigint:true}),named=await lstat(name,{bigint:true});
   if(offset!==content.length||!actual.subarray(0,offset).equals(content)||before.dev!==after.dev||before.ino!==after.ino||before.size!==after.size||before.mtimeNs!==after.mtimeNs||before.ctimeNs!==after.ctimeNs||named.dev!==before.dev||named.ino!==before.ino)throw Error("Published proof bytes changed");
  }finally{await file.close();}
 };
 try{
  await verify();await checkBytes(temporary);signal?.throwIfAborted();
  await link(temporary,path);published=true;
  await verify();await checkBytes(path);signal?.throwIfAborted();
  return async()=>removeOwned(path);
 }catch(error){if(published)await removeOwned(path);throw error;}
 finally{await removeOwned(temporary);}
}
